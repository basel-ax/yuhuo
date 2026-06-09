use std::fmt;

/// Errors that can occur during YouTube API operations.
#[derive(Debug)]
pub enum YoutubeError {
    /// No active live chat found for the video.
    NoLiveChat,
    /// HTTP request failed.
    Http(String),
}

impl fmt::Display for YoutubeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoLiveChat => write!(f, "no active live chat found for this video"),
            Self::Http(msg) => write!(f, "HTTP error: {msg}"),
        }
    }
}

impl std::error::Error for YoutubeError {}

impl From<reqwest::Error> for YoutubeError {
    fn from(e: reqwest::Error) -> Self {
        Self::Http(e.to_string())
    }
}
