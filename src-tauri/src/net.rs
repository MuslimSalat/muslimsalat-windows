//! Talking to muslimsalat.com. Only the place and the user's own choices are sent.

use ms_core::api::{self, Answer, Method, Query};
use ms_core::cache::Month;
use ms_core::config;
use ms_core::updates::{self, Feed};
use std::time::Duration;
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

#[derive(Debug, Clone, PartialEq)]
pub enum Failure {
    /// The server could not be reached.
    Offline(String),
    /// It answered, but not usefully.
    Server(String),
    NotFound(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Failure::Offline(m) => write!(f, "offline: {m}"),
            Failure::Server(m) => write!(f, "server: {m}"),
            Failure::NotFound(m) => write!(f, "{m}"),
        }
    }
}

pub struct Client {
    agent: ureq::Agent,
    base: String,
}

struct Reply {
    status: u16,
    body: String,
    etag: Option<String>,
}

impl Client {
    pub fn new() -> Client {
        let tls = TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build();
        let agent = ureq::Agent::config_builder()
            .tls_config(tls)
            .timeout_global(Some(Duration::from_secs(20)))
            .http_status_as_error(false)
            .user_agent(format!("MuslimSalat-Windows/{}", config::VERSION))
            .build()
            .into();
        let base = match std::env::var("MS_API_BASE") {
            Ok(b) if cfg!(debug_assertions) => b,
            _ => config::API_BASE.to_string(),
        };
        Client { agent, base }
    }

    fn get(&self, url: &str, etag: Option<&str>) -> Result<Reply, Failure> {
        let mut request = self.agent.get(url).header("X-API-Key", config::API_KEY).header("Accept", "application/json");
        if let Some(tag) = etag {
            request = request.header("If-None-Match", tag);
        }
        let mut response = request.call().map_err(|e| Failure::Offline(e.to_string()))?;
        let status = response.status().as_u16();
        let etag = response.headers().get("etag").and_then(|v| v.to_str().ok()).map(str::to_string);
        let body = response.body_mut().read_to_string().map_err(|e| Failure::Offline(e.to_string()))?;
        Ok(Reply { status, body, etag })
    }

    fn answer(&self, url: &str) -> Result<Answer, Failure> {
        let reply = self.get(url, None)?;
        api::parse(&reply.body).map_err(|e| match e {
            api::Error::PlaceNotFound(m) => Failure::NotFound(m),
            api::Error::Bad(m) => Failure::Server(format!("status {}: {m}", reply.status)),
        })
    }

    pub fn month(&self, query: &Query, (year, month): Month) -> Result<Answer, Failure> {
        self.answer(&api::month_url(&self.base, query, year, month))
    }

    pub fn search(&self, query: &Query) -> Result<Answer, Failure> {
        self.answer(&api::search_url(&self.base, query))
    }

    pub fn methods(&self) -> Result<Vec<Method>, Failure> {
        let reply = self.get(&api::methods_url(&self.base), None)?;
        api::parse_methods(&reply.body).map_err(|e| Failure::Server(e.to_string()))
    }

    /// `Ok(None)`: nothing new since `etag`.
    pub fn apps(&self, etag: Option<&str>) -> Result<Option<(Feed, Option<String>)>, Failure> {
        let reply = self.get(&api::apps_url(&self.base), etag)?;
        if reply.status == 304 {
            return Ok(None);
        }
        match updates::parse(&reply.body) {
            Some(feed) if reply.status == 200 => Ok(Some((feed, reply.etag))),
            _ => Err(Failure::Server(format!("no update feed (status {})", reply.status))),
        }
    }
}
