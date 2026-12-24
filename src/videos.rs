//! Videos stay where the company put them, on YouTube or Vimeo. A guest's browser goes there only after they press play.

use std::collections::HashSet;

use laravel::validation::invalid;
use serde::Serialize;

use crate::models::VideoLink;

#[derive(Debug, PartialEq, Eq, Hash)]
pub enum Video {
    YouTube(String),
    /// The second part is the key of a video that only people with its link can watch.
    Vimeo(String, Option<String>),
}

/// What the player on a page needs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Player {
    pub title: String,
    pub site: &'static str,
    pub src: String,
}

/// The players of these videos, without any that can't be read.
pub fn players(links: &[VideoLink]) -> Vec<Player> {
    links
        .iter()
        .filter_map(|link| Some(Video::read(&link.url)?.player(&link.title)))
        .collect()
}

/// Refuse a link that isn't one video, or one that is there twice.
pub fn check(links: &[VideoLink]) -> laravel::Result<()> {
    let mut videos = HashSet::new();

    for (index, link) in links.iter().enumerate() {
        let Some(video) = Video::read(&link.url) else {
            invalid!(format!("videos.{index}.url") => "Copy the link of one video on YouTube or Vimeo.");
        };

        if !videos.insert(video) {
            invalid!(format!("videos.{index}.url") => "This video is already on the list.");
        }
    }

    Ok(())
}

impl Video {
    /// Read the address of a video as people copy it.
    pub fn read(address: &str) -> Option<Self> {
        let address = address.trim();
        let address = address
            .strip_prefix("https://")
            .or_else(|| address.strip_prefix("http://"))
            .unwrap_or(address);
        let address = address.split('#').next()?;
        let (page, query) = address.split_once('?').unwrap_or((address, ""));
        let value = |name: &str| {
            query
                .split('&')
                .filter_map(|part| part.split_once('='))
                .find_map(|(key, value)| (key == name).then_some(value))
        };
        let mut parts = page.split('/').filter(|part| !part.is_empty());
        let host = parts.next()?.to_lowercase();
        let host = host
            .strip_prefix("www.")
            .or_else(|| host.strip_prefix("m."))
            .unwrap_or(&host);
        let parts: Vec<&str> = parts.collect();

        match (host, parts.as_slice()) {
            ("youtu.be", [code, ..]) => youtube(code),
            ("youtube.com", ["watch"]) => youtube(value("v")?),
            ("youtube.com" | "youtube-nocookie.com", ["shorts" | "embed" | "live", code, ..]) => youtube(code),
            ("vimeo.com", [number]) => vimeo(number, None),
            ("vimeo.com", [number, key]) => vimeo(number, Some(key)),
            ("player.vimeo.com", ["video", number]) => vimeo(number, value("h")),
            _ => None,
        }
    }

    pub fn player(&self, title: &str) -> Player {
        let (site, src) = match self {
            // The address that keeps no cookies until the video plays...
            Self::YouTube(code) => (
                "YouTube",
                format!("https://www.youtube-nocookie.com/embed/{code}?autoplay=1&rel=0"),
            ),
            Self::Vimeo(number, key) => (
                "Vimeo",
                format!(
                    "https://player.vimeo.com/video/{number}?autoplay=1&dnt=1{}",
                    key.as_ref().map(|key| format!("&h={key}")).unwrap_or_default()
                ),
            ),
        };

        Player {
            title: title.to_owned(),
            site,
            src,
        }
    }
}

fn youtube(code: &str) -> Option<Video> {
    let is_code = code.len() == 11
        && code
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "-_".contains(letter));

    is_code.then(|| Video::YouTube(code.to_owned()))
}

fn vimeo(number: &str, key: Option<&str>) -> Option<Video> {
    let is_number = (6..=12).contains(&number.len()) && number.bytes().all(|letter| letter.is_ascii_digit());
    let is_key = |key: &str| (6..=20).contains(&key.len()) && key.bytes().all(|letter| letter.is_ascii_hexdigit());

    (is_number && key.is_none_or(is_key)).then(|| Video::Vimeo(number.to_owned(), key.map(str::to_owned)))
}

#[cfg(test)]
mod tests {
    use super::Video;

    #[test]
    fn addresses_are_read_as_people_copy_them() {
        let youtube = Some(Video::YouTube("aBcDe-_1234".to_owned()));

        for address in [
            "https://www.youtube.com/watch?v=aBcDe-_1234",
            "https://m.youtube.com/watch?app=desktop&v=aBcDe-_1234&t=42s",
            "youtu.be/aBcDe-_1234?si=x",
            "https://youtube.com/shorts/aBcDe-_1234",
            " https://www.youtube.com/live/aBcDe-_1234#top ",
        ] {
            assert_eq!(Video::read(address), youtube, "{address}");
        }

        assert_eq!(
            Video::read("https://vimeo.com/123456789/abcdef1234"),
            Some(Video::Vimeo("123456789".to_owned(), Some("abcdef1234".to_owned())))
        );
        assert_eq!(
            Video::read("https://player.vimeo.com/video/123456789?h=abcdef1234"),
            Video::read("https://vimeo.com/123456789/abcdef1234")
        );
    }

    #[test]
    fn anything_else_is_no_video() {
        for address in [
            "",
            "https://example.com/watch?v=aBcDe-_1234",
            "https://youtube.com.example.com/watch?v=aBcDe-_1234",
            "https://www.youtube.com/@someone",
            "https://www.youtube.com/watch?v=short",
            "https://youtu.be/aBcDe\"onload",
            "https://vimeo.com/channels/staffpicks",
            "https://vimeo.com/123456789/x&autoplay",
            "javascript:alert(1)",
        ] {
            assert_eq!(Video::read(address), None, "{address}");
        }
    }
}
