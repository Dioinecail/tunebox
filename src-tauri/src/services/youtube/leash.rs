//! Other programs, started so that nothing of them can outlive a cancel or
//! Soulgem itself.
use std::{
    io::{self, BufRead, BufReader, ErrorKind, Read},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::Duration,
};

/// More than any answer needs, and too little to fill the memory.
const MOST: u64 = 64 * 1024 * 1024;
const COMPLAINTS: usize = 8 * 1024;

/// Holds one program at a time, along with everything that program starts.
/// Any thread may cut it, and then no other one can start.
#[derive(Default)]
pub struct Leash {
    held: Mutex<Option<job::Job>>,
    cut: AtomicBool,
}

impl Leash {
    pub fn cut(&self) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        self.cut.store(true, Ordering::Release);
        *held = None;
    }

    pub fn is_cut(&self) -> bool {
        self.cut.load(Ordering::Acquire)
    }

    pub fn start(&self, command: &mut Command) -> io::Result<Child> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if self.is_cut() {
            return Err(ErrorKind::Interrupted.into());
        }
        let (child, job) = job::start(command)?;
        *held = Some(job);
        Ok(child)
    }

    /// Run a program to its end. `line` gets what it prints. Returns how it
    /// ended and the last of its complaints.
    pub fn run(
        &self,
        command: &mut Command,
        mut line: impl FnMut(&str),
    ) -> io::Result<(ExitStatus, String)> {
        let mut child = self.start(
            command
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped()),
        )?;
        let complaints = child.stderr.take().map(|pipe| thread::spawn(|| end(pipe)));
        if let Some(pipe) = child.stdout.take() {
            let mut pipe = BufReader::new(pipe.take(MOST));
            let mut bytes = Vec::new();
            while pipe.read_until(b'\n', &mut bytes).is_ok_and(|n| n > 0) {
                line(String::from_utf8_lossy(&bytes).trim_end());
                bytes.clear();
            }
        }
        let status = child.wait()?;
        let complaints = complaints.and_then(|thread| thread.join().ok());
        if self.is_cut() {
            return Err(ErrorKind::Interrupted.into());
        }
        Ok((status, complaints.unwrap_or_default()))
    }

    /// Like `run`, but gives up after a while.
    pub fn ask(
        self: &Arc<Self>,
        command: &mut Command,
        patience: Duration,
    ) -> io::Result<(ExitStatus, String, String)> {
        let (answered, answer) = mpsc::channel::<()>();
        let (leash, late) = (self.clone(), Arc::new(AtomicBool::new(false)));
        let flag = late.clone();
        thread::spawn(move || {
            if answer.recv_timeout(patience) == Err(RecvTimeoutError::Timeout) {
                flag.store(true, Ordering::Release);
                leash.cut();
            }
        });
        let mut text = String::new();
        let result = self.run(command, |line| {
            text.push_str(line);
            text.push('\n');
        });
        drop(answered);
        if late.load(Ordering::Acquire) {
            return Err(ErrorKind::TimedOut.into());
        }
        result.map(|(status, complaints)| (status, text, complaints))
    }
}

fn end(mut pipe: impl Read) -> String {
    let mut kept = Vec::new();
    let mut bytes = [0; 4096];
    while let Ok(n @ 1..) = pipe.read(&mut bytes) {
        kept.extend(&bytes[..n]);
        kept.drain(..kept.len().saturating_sub(COMPLAINTS));
    }
    String::from_utf8_lossy(&kept).into_owned()
}

#[cfg(windows)]
mod job {
    use std::{
        io,
        os::windows::{io::AsRawHandle, process::CommandExt},
        process::{Child, Command},
    };
    use windows::Win32::{
        Foundation::{CloseHandle, HANDLE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First,
                Thread32Next,
            },
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
                JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
                SetInformationJobObject,
            },
            Threading::{
                BELOW_NORMAL_PRIORITY_CLASS, CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenThread,
                ResumeThread, THREAD_SUSPEND_RESUME,
            },
        },
    };

    /// Closed once it's dropped. For a job that also ends every program in it,
    /// just like Soulgem closing or crashing does.
    pub struct Handle(HANDLE);
    pub type Job = Handle;

    // A handle belongs to the process, not to a thread.
    unsafe impl Send for Handle {}

    impl Drop for Handle {
        fn drop(&mut self) {
            let _ = unsafe { CloseHandle(self.0) };
        }
    }

    pub fn start(command: &mut Command) -> io::Result<(Child, Job)> {
        let job = Handle(unsafe { CreateJobObjectW(None, None) }?);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )
        }?;
        // It waits until it is in the job, so nothing it starts can slip out.
        // The music goes first when the processor is busy.
        let flags = CREATE_NO_WINDOW | CREATE_SUSPENDED | BELOW_NORMAL_PRIORITY_CLASS;
        let mut child = command.creation_flags(flags.0).spawn()?;
        let joined = unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) }
            .and_then(|()| resume(child.id()));
        if let Err(e) = joined {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e.into());
        }
        Ok((child, job))
    }

    fn resume(process: u32) -> windows::core::Result<()> {
        let list = Handle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) }?);
        let mut thread = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        unsafe { Thread32First(list.0, &mut thread) }?;
        while thread.th32OwnerProcessID != process {
            unsafe { Thread32Next(list.0, &mut thread) }?;
        }
        let thread =
            Handle(unsafe { OpenThread(THREAD_SUSPEND_RESUME, false, thread.th32ThreadID) }?);
        if unsafe { ResumeThread(thread.0) } == u32::MAX {
            return Err(windows::core::Error::from_thread());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod job {
    use std::{
        io,
        os::unix::process::CommandExt,
        process::{Child, Command},
    };

    pub struct Job(u32);

    pub fn start(command: &mut Command) -> io::Result<(Child, Job)> {
        let child = command.process_group(0).spawn()?;
        let group = child.id();
        Ok((child, Job(group)))
    }

    impl Drop for Job {
        fn drop(&mut self) {
            let _ = Command::new("kill")
                .args(["-KILL", "--", &format!("-{}", self.0)])
                .status();
        }
    }
}
