//! The app's one piece of shared state, what is saved of it, and what the pages are told.

use crate::audio::Player;
use crate::net::Client;
use chrono::{DateTime, Duration, Utc};
use ms_core::api::Method;
use ms_core::cache::Cache;
use ms_core::config;
use ms_core::engine;
use ms_core::settings::Settings;
use ms_core::store;
use ms_core::updates::{Memory, Offer};
use ms_core::view::{self, Live, Playing, Trouble, View};
use ms_platform::Startup;
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub paused_until: Option<DateTime<Utc>>,
}

pub struct Sounding {
    pub id: u64,
    pub tag: String,
    pub what: Playing,
}

pub struct Inner {
    pub settings: Settings,
    pub cache: Option<Cache>,
    pub engine: engine::State,
    pub memory: Memory,
    pub session: Session,
    pub methods: Vec<Method>,

    pub fetching: bool,
    pub trouble: Option<Trouble>,
    pub retry_at: Option<DateTime<Utc>>,
    pub failures: u32,
    pub place_problem: Option<String>,

    pub adhan: Option<Sounding>,
    /// A sound being tried out in Settings: its id and name.
    pub preview: Option<(u64, &'static str)>,

    pub checking: bool,
    pub next_check: DateTime<Utc>,
    pub locating: bool,
    pub next_locate: DateTime<Utc>,
    pub location_problem: Option<&'static str>,
    pub store_update: bool,
    pub startup: Startup,

    pub started_at: DateTime<Utc>,
    pub last_tick: DateTime<Utc>,
}

pub struct Shared {
    inner: Mutex<Inner>,
    pub player: Player,
    pub client: Client,
    pub dir: PathBuf,
    pub h24: AtomicBool,
    pub flyout_pinned: AtomicBool,
    offset: Duration,
    /// The state the pages were last sent, to send only changes.
    pub published: Mutex<String>,
}

/// Everything a page needs to draw itself.
#[derive(Serialize)]
pub struct Payload {
    pub view: View,
    pub settings: Settings,
    pub now_ms: i64,
    pub h24: bool,
    pub version: &'static str,
    pub packaged: bool,
    pub support_enabled: bool,
    pub donate_url: &'static str,
    pub site_url: &'static str,
    pub place_problem: Option<String>,
    pub location_problem: Option<&'static str>,
    pub locating: bool,
    pub preview: Option<&'static str>,
    pub paused_until_ms: Option<i64>,
    pub startup: &'static str,
    pub pinned: bool,
    /// A newer version, from the update feed or the Store.
    pub update_version: Option<String>,
    pub update_url: String,
    pub checked_ms: Option<i64>,
}

fn clock_offset() -> Duration {
    // For trying a prayer time without waiting for it. Debug builds only.
    if cfg!(debug_assertions) {
        if let Some(s) = std::env::var("MS_CLOCK_OFFSET").ok().and_then(|v| v.parse().ok()) {
            return Duration::seconds(s);
        }
    }
    Duration::zero()
}

pub fn device_tz() -> String {
    iana_time_zone::get_timezone().unwrap_or_default()
}

impl Shared {
    pub fn load(dir: PathBuf, player: Player) -> Shared {
        let offset = clock_offset();
        let now = Utc::now() + offset;
        let mut settings: Settings = store::load(&dir, "settings.json").unwrap_or_default();
        settings.normalise();
        let inner = Inner {
            settings,
            cache: store::load(&dir, "cache.json"),
            engine: store::load(&dir, "state.json").unwrap_or_default(),
            memory: store::load(&dir, "updates.json").unwrap_or_default(),
            session: store::load(&dir, "session.json").unwrap_or_default(),
            methods: store::load(&dir, "methods.json").unwrap_or_default(),
            fetching: false,
            trouble: None,
            retry_at: None,
            failures: 0,
            place_problem: None,
            adhan: None,
            preview: None,
            checking: false,
            next_check: now,
            locating: false,
            next_locate: now,
            location_problem: None,
            store_update: false,
            startup: ms_platform::launch_at_login(),
            started_at: now,
            last_tick: now,
        };
        Shared {
            inner: Mutex::new(inner),
            player,
            client: Client::new(),
            dir,
            h24: AtomicBool::new(ms_platform::uses_24h()),
            flyout_pinned: AtomicBool::new(false),
            offset,
            published: Mutex::new(String::new()),
        }
    }

    pub fn now(&self) -> DateTime<Utc> {
        Utc::now() + self.offset
    }

    pub fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn h24(&self, s: &Settings) -> bool {
        s.time_24h.unwrap_or_else(|| self.h24.load(Ordering::Relaxed))
    }

    pub fn save<T: Serialize>(&self, name: &str, value: &T) {
        if let Err(e) = store::save(&self.dir, name, value) {
            self.log(&format!("could not save {name}: {e}"));
        }
    }

    /// A short diary of what was sounded, missed and fetched, kept on this PC only.
    pub fn log(&self, line: &str) {
        let path = self.dir.join("app.log");
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 * 1024) {
            let _ = std::fs::rename(&path, self.dir.join("app.old.log"));
        }
        let _ = std::fs::create_dir_all(&self.dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{} {line}", self.now().format("%Y-%m-%dT%H:%M:%SZ"));
        }
        if cfg!(debug_assertions) {
            eprintln!("{line}");
        }
    }

    pub fn view(&self, inner: &Inner, now: DateTime<Utc>) -> View {
        let live = Live {
            fetching: inner.fetching,
            trouble: inner.trouble,
            playing: inner.adhan.as_ref().map(|a| a.what.clone()),
            paused: inner.session.paused_until.is_some_and(|t| t > now),
        };
        view::build(&inner.settings, inner.cache.as_ref(), &inner.memory, &live, self.h24.load(Ordering::Relaxed), now)
    }

    pub fn payload(&self) -> Payload {
        let now = self.now();
        let inner = self.lock();
        let startup = match inner.startup {
            Startup::On => "on",
            Startup::Off => "off",
            Startup::BlockedByUser => "blocked_user",
            Startup::BlockedByPolicy => "blocked_policy",
        };
        Payload {
            view: self.view(&inner, now),
            h24: self.h24(&inner.settings),
            settings: inner.settings.clone(),
            now_ms: now.timestamp_millis(),
            version: config::VERSION,
            packaged: ms_platform::is_packaged(),
            support_enabled: config::SUPPORT_ENABLED,
            donate_url: config::DONATE_URL,
            site_url: config::SITE_URL,
            place_problem: inner.place_problem.clone(),
            location_problem: inner.location_problem,
            locating: inner.locating,
            preview: inner.preview.map(|p| p.1),
            paused_until_ms: inner.session.paused_until.filter(|t| *t > now).map(|t| t.timestamp_millis()),
            startup,
            pinned: self.flyout_pinned.load(Ordering::Relaxed),
            update_version: match inner.memory.available(config::VERSION).or_else(|| inner.memory.required(config::VERSION)) {
                Some(Offer::Available { version, .. } | Offer::Required { version, .. }) => Some(version),
                _ => inner.store_update.then(|| "A newer version".to_string()),
            },
            update_url: match inner.memory.available(config::VERSION) {
                Some(Offer::Available { url, .. }) => url,
                _ => String::new(),
            },
            checked_ms: inner.memory.checked_at.map(|t| t.timestamp_millis()),
        }
    }
}
