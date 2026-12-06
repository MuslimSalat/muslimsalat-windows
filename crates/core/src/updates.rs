//! New data and new versions (SPEC §7).

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Platform {
    pub latest: String,
    pub minimum: String,
    pub store_url: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Notice {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feed {
    pub data_version: String,
    #[serde(default)]
    pub notice: Option<Notice>,
    pub platforms: HashMap<String, Platform>,
}

/// `None` for anything that is not the feed (offline pages, a server without it: it answers
/// "place not found"). A failed check does nothing.
pub fn parse(body: &str) -> Option<Feed> {
    serde_json::from_str::<Feed>(body).ok().filter(|f| !f.data_version.is_empty())
}

/// Versions part by part as numbers: 1.10.0 is newer than 1.9.0.
pub fn compare(a: &str, b: &str) -> Ordering {
    let parts = |v: &str| -> Vec<u64> {
        v.trim().split('.').map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(0)).collect()
    };
    let (a, b) = (parts(a), parts(b));
    (0..a.len().max(b.len())).map(|i| a.get(i).unwrap_or(&0).cmp(b.get(i).unwrap_or(&0))).find(|o| *o != Ordering::Equal).unwrap_or(Ordering::Equal)
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memory {
    pub feed: Option<Feed>,
    pub etag: Option<String>,
    pub checked_at: Option<chrono::DateTime<chrono::Utc>>,
    pub dismissed_version: Option<String>,
    pub seen_notice: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Offer {
    /// Older than the minimum: asked on every launch, and nothing is ever blocked.
    Required { version: String, message: String, url: String },
    Notice { id: String, text: String, url: String },
    Available { version: String, message: String, url: String },
}

impl Memory {
    pub fn data_version(&self) -> Option<&str> {
        self.feed.as_ref().map(|f| f.data_version.as_str())
    }

    fn platform(&self) -> Option<&Platform> {
        self.feed.as_ref()?.platforms.get(crate::config::PLATFORM)
    }

    pub fn required(&self, installed: &str) -> Option<Offer> {
        let p = self.platform()?;
        (compare(installed, &p.minimum) == Ordering::Less)
            .then(|| Offer::Required { version: p.latest.clone(), message: p.message.clone(), url: p.store_url.clone() })
    }

    pub fn available(&self, installed: &str) -> Option<Offer> {
        let p = self.platform()?;
        (compare(installed, &p.latest) == Ordering::Less)
            .then(|| Offer::Available { version: p.latest.clone(), message: p.message.clone(), url: p.store_url.clone() })
    }

    pub fn notice(&self) -> Option<Offer> {
        let n = self.feed.as_ref()?.notice.as_ref()?;
        (self.seen_notice.as_deref() != Some(&n.id))
            .then(|| Offer::Notice { id: n.id.clone(), text: n.text.clone(), url: n.url.clone() })
    }

    /// The notice, or else an update not yet dismissed.
    pub fn quiet_offer(&self, installed: &str) -> Option<Offer> {
        self.notice().or_else(|| {
            self.available(installed).filter(|o| matches!(o, Offer::Available { version, .. } if self.dismissed_version.as_ref() != Some(version)))
        })
    }
}
