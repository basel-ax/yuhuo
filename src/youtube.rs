use crate::errors::YoutubeError;
use serde::Deserialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::mpsc;

/// YouTube Data API v3 client for fetching live chat messages.
#[derive(Debug)]
pub struct YouTubeClient {
    api_key: String,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct VideoResponse {
    items: Vec<VideoItem>,
}

#[derive(Debug, Deserialize)]
struct VideoItem {
    live_streaming_details: Option<LiveStreamingDetails>,
}

#[derive(Debug, Deserialize)]
struct LiveStreamingDetails {
    #[serde(rename = "activeLiveChatId")]
    active_live_chat_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct LiveChatResponse {
    items: Vec<ChatMessage>,
    #[serde(rename = "nextPageToken")]
    next_page_token: Option<String>,
    #[serde(rename = "pollingIntervalMillis")]
    polling_interval_millis: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    snippet: MessageSnippet,
}

#[derive(Debug, Deserialize)]
struct MessageSnippet {
    #[serde(rename = "displayMessage")]
    display_message: String,
}

impl YouTubeClient {
    /// Creates a new client with the given YouTube Data API v3 key.
    pub fn new(api_key: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("reqwest Client::builder() never fails with default settings");
        Self { api_key, client }
    }

    /// Fetches the live chat ID for a video.
    async fn get_live_chat_id(&self, video_id: &str) -> Result<String, YoutubeError> {
        let url = format!(
            "https://www.googleapis.com/youtube/v3/videos\
             ?part=liveStreamingDetails&id={}&key={}",
            video_id, self.api_key
        );
        let resp: VideoResponse = self.client.get(&url).send().await?.json().await?;
        let details = resp
            .items
            .first()
            .and_then(|i| i.live_streaming_details.as_ref())
            .ok_or(YoutubeError::NoLiveChat)?;
        details
            .active_live_chat_id
            .clone()
            .ok_or(YoutubeError::NoLiveChat)
    }

    /// Fetches one page of live chat messages.
    async fn fetch_page(
        &self,
        live_chat_id: &str,
        page_token: Option<&str>,
    ) -> Result<LiveChatResponse, YoutubeError> {
        let mut url = format!(
            "https://www.googleapis.com/youtube/v3/liveChat/messages\
             ?part=snippet&liveChatId={}&maxResults=200&key={}",
            live_chat_id, self.api_key
        );
        if let Some(token) = page_token {
            url.push_str("&pageToken=");
            url.push_str(token);
        }
        let resp: LiveChatResponse = self.client.get(&url).send().await?.json().await?;
        Ok(resp)
    }

    /// Polls live chat messages in a loop, sending each display message
    /// through the given channel. Runs until cancelled.
    ///
    /// Automatically resolves the live chat ID from the video ID.
    pub async fn poll_comments(
        &self,
        video_id: &str,
        tx: mpsc::Sender<String>,
        cancel: Arc<AtomicBool>,
    ) -> Result<(), YoutubeError> {
        let live_chat_id = self.get_live_chat_id(video_id).await?;

        tracing::event!(
            name: "youtube.connected",
            tracing::Level::INFO,
            youtube.video_id = video_id,
        );

        let mut page_token: Option<String> = None;
        loop {
            if cancel.load(Ordering::Relaxed) {
                break;
            }

            let resp = self.fetch_page(&live_chat_id, page_token.as_deref()).await?;

            for msg in &resp.items {
                let text = msg.snippet.display_message.trim().to_owned();
                if !text.is_empty() {
                    if tx.send(text).await.is_err() {
                        // Receiver dropped — we're done.
                        return Ok(());
                    }
                }
            }

            page_token = resp.next_page_token;
            let poll_ms = resp.polling_interval_millis.unwrap_or(2000).max(1000);
            tokio::time::sleep(Duration::from_millis(poll_ms)).await;
        }
        Ok(())
    }
}
