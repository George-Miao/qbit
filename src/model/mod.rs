//! Model types used in the API.

use std::{
    fmt::{Display, Write},
    path::PathBuf,
    str::FromStr,
};

use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};

mod_use::mod_use![app, log, sync, torrent, transfer, search, rss];

/// API key used for stateless bearer authentication.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiKey(pub String);

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApiKey([REDACTED])")
    }
}

/// Username and password used to authenticate with qBittorrent.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credential {
    username: String,
    password: String,
}

impl std::fmt::Debug for Credential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Credential([REDACTED])")
    }
}

impl Credential {
    /// Create WebUI credentials from a username and password.
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Self {
        Self {
            username: username.into(),
            password: password.into(),
        }
    }

    /// Return a dummy credential when you passed in the cookie instead of
    /// actual credential.
    pub fn dummy() -> Self {
        Self {
            username: "".to_owned(),
            password: "".to_owned(),
        }
    }

    /// Return whether these are placeholder credentials for cookie-based
    /// authentication.
    pub fn is_dummy(&self) -> bool {
        self.username.is_empty() && self.password.is_empty()
    }
}

/// Torrent category configuration returned by qBittorrent.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Category {
    /// Category name.
    pub name: String,
    /// Default save path assigned to the category.
    pub save_path: PathBuf,
}

/// Tracker information for a torrent.
#[derive(Debug, Deserialize, PartialEq, Eq, Clone)]
pub struct Tracker {
    /// Tracker url
    pub url: String,
    /// Tracker status. See the table below for possible values
    pub status: TrackerStatus,
    /// Tracker priority tier. Lower tier trackers are tried before higher
    /// tiers. Tier numbers are valid when `>= 0`, `< 0` is used as placeholder
    /// when `tier` does not exist for special entries (such as DHT).
    pub tier: i64,
    /// Number of peers for current torrent, as reported by the tracker
    pub num_peers: i64,
    /// Number of seeds for current torrent, as reported by the tracker
    pub num_seeds: i64,
    /// Number of leeches for current torrent, as reported by the tracker
    pub num_leeches: i64,
    /// Number of completed downloads for current torrent, as reported by the
    /// tracker
    pub num_downloaded: i64,
    /// Tracker message (there is no way of knowing what this message is - it's
    /// up to tracker admins)
    pub msg: String,
    /// Next announce timestamp (added in qBittorrent 5.2.0, Web API v2.13.0)
    #[serde(default)]
    pub next_announce: i64,
    /// Minimum announce interval in seconds (added in qBittorrent 5.2.0, Web
    /// API v2.13.0)
    #[serde(default)]
    pub min_announce: i64,
}

/// Current state of a torrent tracker.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    serde_repr::Serialize_repr,
    serde_repr::Deserialize_repr,
)]
#[repr(i8)]
pub enum TrackerStatus {
    /// Tracker is disabled (used for DHT, PeX, and LSD)
    Disabled     = 0,
    /// Tracker has not been contacted yet
    NotContacted = 1,
    /// Tracker has been contacted and is working
    Working      = 2,
    /// Tracker is updating
    Updating     = 3,
    /// Tracker has been contacted, but it is not working (or doesn't send
    /// proper replies)
    NotWorking   = 4,
    /// Tracker error (added in qBittorrent 5.2.0, Web API v2.13.0)
    TrackerError = 5,
    /// Tracker is unreachable (added in qBittorrent 5.2.0, Web API v2.13.0)
    Unreachable  = 6,
}

/// Type that can be either an integer or a string.
#[derive(Debug, Clone, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum IntOrStr {
    /// Integer representation used by older qBittorrent versions.
    Int(i64),
    /// String representation used by newer qBittorrent versions.
    Str(String),
}

impl Display for IntOrStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IntOrStr::Int(i) => write!(f, "{i}"),
            IntOrStr::Str(s) => write!(f, "{s}"),
        }
    }
}

/// A wrapper around `Vec<T>` that implements `FromStr` and `ToString` as
/// `C`-separated strings where `C` is a char.
/// An empty string represents an empty list. Separators in a non-empty
/// string preserve empty fields for the element parser.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
pub struct Sep<T, const C: char>(Vec<T>);

impl<T: FromStr, const C: char> FromStr for Sep<T, C> {
    type Err = T::Err;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Ok(Self(Vec::new()));
        }
        s.split(C)
            .map(T::from_str)
            .collect::<Result<_, _>>()
            .map(Self)
    }
}

/// A wrapper around `str` that ensures the string is non-empty.
pub struct NonEmptyStr<T>(T);

impl<T: AsRef<str>> NonEmptyStr<T> {
    /// Return the wrapped non-empty string.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    /// Wrap `s` when it is non-empty, otherwise return `None`.
    pub fn new(s: T) -> Option<Self> {
        if s.as_ref().is_empty() {
            None
        } else {
            Some(NonEmptyStr(s))
        }
    }
}

impl<T: Display, const C: char> Display for Sep<T, C> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0.as_slice() {
            [] => Ok(()),
            [x] => x.fmt(f),
            [x, xs @ ..] => {
                x.fmt(f)?;
                for x in xs {
                    f.write_char(C)?;
                    x.fmt(f)?;
                }
                Ok(())
            }
        }
    }
}

impl<V: Into<Vec<T>>, T, const C: char> From<V> for Sep<T, C> {
    fn from(inner: V) -> Self {
        Sep(inner.into())
    }
}

#[test]
fn test_auth_debug_redaction() {
    let key = ApiKey("test-key".into());
    let credential = Credential::new("test-user", "test-password");

    for debug in [format!("{key:?}"), format!("{key:#?}")] {
        assert!(debug.contains("ApiKey"));
        assert!(!debug.contains("test-key"));
    }
    for debug in [format!("{credential:?}"), format!("{credential:#?}")] {
        assert!(debug.contains("Credential"));
        assert!(!debug.contains("test-user"));
        assert!(!debug.contains("test-password"));
    }

    assert_eq!(serde_json::to_value(&key).unwrap(), "test-key");
    assert_eq!(
        serde_urlencoded::to_string(&credential).unwrap(),
        "username=test-user&password=test-password"
    );
}

#[test]
fn test_sep() {
    let sep = Sep::<u8, '|'>::from(vec![1, 2, 3]);
    assert_eq!(sep.to_string(), "1|2|3");

    let sep = Sep::<u8, '\n'>::from(vec![1, 2, 3]);
    assert_eq!(sep.to_string(), "1\n2\n3");

    let sep = Sep::<u8, '|'>::from(vec![1]);
    assert_eq!(sep.to_string(), "1");

    let sep = Sep::<u8, '|'>::from(vec![]);
    assert_eq!(sep.to_string(), "");
}

#[test]
fn empty_separated_lists_round_trip() {
    let indexes = Sep::<u8, '|'>::from(vec![]);
    assert_eq!(
        indexes.to_string().parse::<Sep<u8, '|'>>().unwrap(),
        indexes
    );

    let tags = Sep::<String, ','>::from(vec![]);
    let json = serde_json::to_string(&tags).unwrap();
    assert_eq!(
        serde_json::from_str::<Sep<String, ','>>(&json).unwrap(),
        tags
    );
}

#[test]
fn nonempty_lists_preserve_empty_fields() {
    let tags: Sep<String, ','> = ",a,,b,".parse().unwrap();
    assert_eq!(tags.to_string(), ",a,,b,");
    assert!("1||2".parse::<Sep<u8, '|'>>().is_err());
}
