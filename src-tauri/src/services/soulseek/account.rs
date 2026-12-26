//! The Soulseek name and password, kept by Windows itself (Credential Manager)
//! and never in Soulgem's files.

#[derive(Clone, PartialEq)]
pub struct Account {
    pub name: String,
    pub password: String,
}

impl Account {
    /// What Soulseek accepts as a name. `None` when it wouldn't.
    pub fn new(name: &str, password: &str) -> Option<Self> {
        let name = name.trim();
        let plain = |c: char| c.is_ascii_graphic() || c == ' ';
        let fits = (1..=30).contains(&name.len()) && name.chars().all(plain);
        (fits && !password.is_empty() && password.len() <= 200).then(|| Self {
            name: name.to_owned(),
            password: password.to_owned(),
        })
    }
}

#[cfg(windows)]
mod store {
    use super::Account;
    use windows::{
        Win32::Security::Credentials::{
            CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree,
            CredReadW, CredWriteW,
        },
        core::{HSTRING, PWSTR},
    };

    pub fn save(entry: &str, account: &Account) -> bool {
        let mut target: Vec<u16> = entry.encode_utf16().chain([0]).collect();
        let mut name: Vec<u16> = account.name.encode_utf16().chain([0]).collect();
        let mut secret = account.password.clone().into_bytes();
        let credential = CREDENTIALW {
            Type: CRED_TYPE_GENERIC,
            TargetName: PWSTR(target.as_mut_ptr()),
            UserName: PWSTR(name.as_mut_ptr()),
            CredentialBlobSize: secret.len() as u32,
            CredentialBlob: secret.as_mut_ptr(),
            Persist: CRED_PERSIST_LOCAL_MACHINE,
            ..Default::default()
        };
        // SAFETY: every pointer is to a buffer above that outlives the call.
        unsafe { CredWriteW(&credential, 0) }
            .inspect_err(|e| tracing::warn!(%e, "Windows didn't keep the Soulseek password"))
            .is_ok()
    }

    pub fn load(entry: &str) -> Option<Account> {
        let mut found = std::ptr::null_mut::<CREDENTIALW>();
        // SAFETY: Windows fills `found`, which is only read before it is freed.
        unsafe {
            CredReadW(&HSTRING::from(entry), CRED_TYPE_GENERIC, None, &mut found).ok()?;
            let credential = &*found;
            let name = credential.UserName.to_string().ok();
            let password = if credential.CredentialBlob.is_null() {
                None
            } else {
                let size = credential.CredentialBlobSize as usize;
                let secret = std::slice::from_raw_parts(credential.CredentialBlob, size);
                String::from_utf8(secret.to_vec()).ok()
            };
            CredFree(found.cast());
            Account::new(&name?, &password?)
        }
    }

    pub fn forget(entry: &str) {
        // SAFETY: only reads the name.
        let _ = unsafe { CredDeleteW(&HSTRING::from(entry), CRED_TYPE_GENERIC, None) };
    }
}

/// Elsewhere the account lasts until Soulgem closes.
#[cfg(not(windows))]
mod store {
    use super::Account;
    pub fn save(_: &str, _: &Account) -> bool {
        false
    }
    pub fn load(_: &str) -> Option<Account> {
        None
    }
    pub fn forget(_: &str) {}
}

pub use store::{forget, load, save};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_names_soulseek_takes() {
        assert!(Account::new(" listener ", "pw").is_some_and(|a| a.name == "listener"));
        for (name, password) in [("", "pw"), ("a", ""), ("né", "pw"), ("a\nb", "pw")] {
            assert!(Account::new(name, password).is_none(), "{name:?}");
        }
        assert!(Account::new(&"x".repeat(31), "pw").is_none());
    }

    #[test]
    #[cfg(windows)]
    fn windows_keeps_and_forgets_an_account() {
        let entry = format!("Soulgem test {}", std::process::id());
        assert!(load(&entry).is_none());
        let account = Account::new("listener", "pässword \"1\"").unwrap();
        assert!(save(&entry, &account));
        let kept = load(&entry);
        forget(&entry);
        assert!(kept.is_some_and(|kept| kept == account));
        assert!(load(&entry).is_none());
    }
}
