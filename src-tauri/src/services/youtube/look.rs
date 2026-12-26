//! What the listener typed: words to search for, or a link to a video or list.
use super::{Problem, leash::Leash, tools::Tools};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use std::{process::Command, sync::Arc, time::Duration};
use tauri::Url;

const RESULTS: usize = 20;
/// Some lists never end.
const LONGEST: usize = 500;
const PATIENCE: Duration = Duration::from_secs(90);

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename = "YouTubeVideo")]
pub struct Video {
    pub id: String,
    pub title: String,
    /// The channel, without the notes YouTube adds to its name.
    pub by: String,
    pub seconds: Option<u32>,
    /// Still being broadcast, or yet to start.
    pub live: bool,
    /// Its place on an album.
    pub track: Option<u32>,
}

#[derive(Clone, Debug, Default, Serialize, Type)]
#[serde(rename = "YouTubeFound")]
pub struct Found {
    /// The name of a playlist, album or channel.
    pub list: Option<String>,
    pub videos: Vec<Video>,
    /// The list goes on, but this is all Soulgem shows.
    pub cropped: bool,
}

#[derive(Debug, PartialEq)]
pub enum Ask {
    Video(String),
    /// The address of a playlist, album or channel.
    List(String),
    Words(String),
}

/// The 11 characters that name a video.
pub fn valid(id: &str) -> bool {
    id.len() == 11 && plain(id)
}

fn plain(id: &str) -> bool {
    id.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Only YouTube's own addresses count as links. Everything else is words.
pub fn read(text: &str) -> Ask {
    let words = || {
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        Ask::Words(words.chars().take(200).collect())
    };
    link(text.trim()).unwrap_or_else(words)
}

fn link(text: &str) -> Option<Ask> {
    if text.contains(char::is_whitespace) {
        return None;
    }
    let url = Url::parse(text)
        .or_else(|_| Url::parse(&format!("https://{text}")))
        .ok()?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let host = url.host_str()?;
    let path: Vec<&str> = url
        .path_segments()?
        .filter(|part| !part.is_empty())
        .collect();
    let query = |name: &str| {
        let (_, value) = url.query_pairs().find(|(key, _)| key == name)?;
        Some(value.into_owned())
    };
    let video = |id: &str| valid(id).then(|| Ask::Video(id.into()));
    if host == "youtu.be" {
        return video(path.first()?);
    }
    if !matches!(
        host,
        "youtube.com" | "www.youtube.com" | "m.youtube.com" | "music.youtube.com"
    ) {
        return None;
    }
    let list = |path: String| Some(Ask::List(format!("https://www.youtube.com/{path}")));
    match path[..] {
        // A video in a playlist means that one video.
        ["watch"] => video(&query("v")?),
        ["shorts" | "live" | "embed" | "v", id, ..] => video(id),
        ["playlist"] => {
            let id = query("list").filter(|id| !id.is_empty() && plain(id))?;
            list(format!("playlist?list={id}"))
        }
        ["results"] => Some(Ask::Words(query("search_query")?)),
        ["search"] => Some(Ask::Words(query("q")?)),
        ["browse", id] if plain(id) => {
            Some(Ask::List(format!("https://music.youtube.com/browse/{id}")))
        }
        ["channel", id, ..] if plain(id) => list(format!("channel/{id}/videos")),
        // Url has already escaped whatever isn't plain.
        [name, ..] if name.len() > 1 && name.starts_with('@') => list(format!("{name}/videos")),
        _ => None,
    }
}

pub fn address(id: &str) -> String {
    format!("https://www.youtube.com/watch?v={id}")
}

fn aim(command: &mut Command, ask: &Ask) {
    command.args(["--flat-playlist", "--dump-single-json"]);
    let address = match ask {
        Ask::Video(id) => address(id),
        Ask::List(address) => {
            // One more than fits, to know whether there is more.
            let items = format!("1:{}", LONGEST + 1);
            command.args(["--playlist-items", &items]);
            address.clone()
        }
        Ask::Words(words) => format!("ytsearch{RESULTS}:{words}"),
    };
    command.arg("--").arg(address);
}

pub fn find(tools: &Tools, text: &str, leash: &Arc<Leash>) -> Result<Found, Problem> {
    let ask = read(text);
    if ask == Ask::Words(String::new()) {
        return Ok(Found::default());
    }
    let mut command = tools.command().ok_or(Problem::Setup)?;
    aim(&mut command, &ask);
    let (status, text, complaints) = leash.ask(&mut command, PATIENCE)?;
    let answer = text
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
        .unwrap_or(Value::Null);
    let mut found = Found::default();
    gather(&answer, &mut found.videos);
    if found.videos.is_empty() && !status.success() {
        return Err(Problem::read(&complaints));
    }
    if let Ask::List(address) = &ask {
        found.list = Some(text_of(&answer, "title")).filter(|name| !name.is_empty());
        // YouTube Music's albums are lists with a name of their own kind.
        let album = [address, &text_of(&answer, "id")]
            .iter()
            .any(|id| id.contains("OLAK5uy_") || id.contains("/browse/MPREb"));
        if album {
            for (i, video) in found.videos.iter_mut().enumerate() {
                video.track = Some(i as u32 + 1);
            }
        }
        found.cropped = found.videos.len() > LONGEST;
    }
    // Deleted and private ones stay in a list without a name.
    found
        .videos
        .retain(|video| !["", "[Private video]", "[Deleted video]"].contains(&&*video.title));
    found.videos.truncate(LONGEST);
    Ok(found)
}

fn text_of(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().trim().to_owned()
}

/// Every video in an answer. Lists can hold other lists.
fn gather(value: &Value, videos: &mut Vec<Video>) {
    if let Some(entries) = value["entries"].as_array() {
        entries.iter().for_each(|entry| gather(entry, videos));
        return;
    }
    let id = text_of(value, "id");
    if !valid(&id) {
        return;
    }
    let by = ["channel", "uploader"]
        .map(|key| text_of(value, key))
        .into_iter()
        .find(|name| !name.is_empty())
        .unwrap_or_default();
    videos.push(Video {
        title: text_of(value, "title"),
        by: super::song::channel(&by).into(),
        seconds: value["duration"].as_f64().map(|s| s.round() as u32),
        live: matches!(
            value["live_status"].as_str(),
            Some("is_live" | "is_upcoming" | "post_live")
        ),
        track: None,
        id,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_youtube_links_are_links() {
        let video = |id: &str| Ask::Video(id.into());
        let list = |address: &str| Ask::List(address.into());
        for (text, expected) in [
            (
                "https://www.youtube.com/watch?v=aqz-KE-bpKQ",
                video("aqz-KE-bpKQ"),
            ),
            (
                " https://youtube.com/watch?list=PL123&index=4&v=aqz-KE-bpKQ&t=9s ",
                video("aqz-KE-bpKQ"),
            ),
            ("https://youtu.be/aqz-KE-bpKQ?si=abc", video("aqz-KE-bpKQ")),
            ("youtu.be/aqz-KE-bpKQ", video("aqz-KE-bpKQ")),
            ("m.youtube.com/shorts/aqz-KE-bpKQ", video("aqz-KE-bpKQ")),
            (
                "https://music.youtube.com/playlist?list=OLAK5uy_abc-1",
                list("https://www.youtube.com/playlist?list=OLAK5uy_abc-1"),
            ),
            (
                "https://www.youtube.com/@Blender/featured",
                list("https://www.youtube.com/@Blender/videos"),
            ),
            (
                "https://www.youtube.com/results?search_query=daft+punk",
                Ask::Words("daft punk".into()),
            ),
        ] {
            assert_eq!(read(text), expected, "{text}");
        }
        for text in [
            "http://www.youtube.com/watch?v=aqz-KE-bpKQ",
            "https://www.youtube.com.example.com/watch?v=aqz-KE-bpKQ",
            "https://example.com/?u=https://youtu.be/aqz-KE-bpKQ",
            "https://youtu.be@example.com/aqz-KE-bpKQ",
            "https://user:pass@youtu.be/aqz-KE-bpKQ",
            "https://youtu.be:8080/aqz-KE-bpKQ",
            "https://www.youtube.com/watch?v=../../etc/x",
            "https://www.youtube.com/watch?v=--exec-abcd-long",
            "https://www.youtube.com/redirect?q=https://example.com",
            "https://127.0.0.1/watch?v=aqz-KE-bpKQ",
            "file:///C:/Windows/win.ini",
            "--exec calc",
            "ytsearch5:x",
        ] {
            assert_eq!(read(text), Ask::Words(text.into()), "{text}");
        }
        assert_eq!(read(" a \n b "), Ask::Words("a b".into()));
    }

    #[test]
    fn words_stay_behind_the_dashes() {
        for text in ["--exec calc", "youtu.be/aqz-KE-bpKQ", "-o x"] {
            let mut command = Command::new("yt-dlp");
            aim(&mut command, &read(text));
            let args: Vec<_> = command.get_args().collect();
            assert_eq!(args[args.len() - 2], "--");
            let last = args[args.len() - 1].to_str().unwrap();
            assert!(
                last.starts_with("ytsearch20:") || last.starts_with("https://www.youtube.com/")
            );
        }
    }

    #[test]
    fn answers_become_a_plain_list() {
        let mut videos = Vec::new();
        gather(
            &json!({ "entries": [
                { "id": "aaaaaaaaaaa", "title": " One ", "channel": "Band - Topic", "duration": 61.6 },
                { "id": "UCnotavideo_but_a_channel", "title": "Channel" },
                null,
                { "entries": [
                    { "id": "bbbbbbbbbbb", "title": "Two", "channel": null, "uploader": "Me", "live_status": "is_live" },
                ]},
            ]}),
            &mut videos,
        );
        assert_eq!(
            videos,
            [
                Video {
                    id: "aaaaaaaaaaa".into(),
                    title: "One".into(),
                    by: "Band".into(),
                    seconds: Some(62),
                    ..Default::default()
                },
                Video {
                    id: "bbbbbbbbbbb".into(),
                    title: "Two".into(),
                    by: "Me".into(),
                    live: true,
                    ..Default::default()
                },
            ]
        );
    }
}
