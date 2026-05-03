use anyhow::{anyhow, Context, Result};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::sync::mpsc;

const BASE: &str = "https://api.deepseek.com";

#[derive(Clone)]
pub struct DeepSeekClient {
    http: reqwest::Client,
    api_key: String,
    model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".into(), content: content.into() }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".into(), content: content.into() }
    }
}

#[derive(Debug)]
pub enum StreamEvent {
    Delta(String),
    Done,
    Error(String),
}

#[derive(Debug, Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: &'a [ChatMessage],
    stream: bool,
    temperature: f32,
}

#[derive(Debug, Deserialize)]
struct ChatChunk {
    #[serde(default)]
    choices: Vec<ChunkChoice>,
}

#[derive(Debug, Deserialize)]
struct ChunkChoice {
    #[serde(default)]
    delta: Delta,
}

#[derive(Debug, Default, Deserialize)]
struct Delta {
    #[serde(default)]
    content: Option<String>,
}

impl DeepSeekClient {
    pub fn new(api_key: String, model: String) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent("deeplaw/0.1")
            .timeout(Duration::from_secs(600))
            .build()?;
        Ok(Self { http, api_key, model })
    }

    pub fn set_model(&mut self, model: String) {
        self.model = model;
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    pub fn stream_chat(&self, messages: Vec<ChatMessage>, tx: mpsc::Sender<StreamEvent>) {
        let client = self.clone();
        tokio::spawn(async move {
            if let Err(e) = client.run_stream(&messages, &tx).await {
                let _ = tx.send(StreamEvent::Error(format!("{e:#}"))).await;
            } else {
                let _ = tx.send(StreamEvent::Done).await;
            }
        });
    }

    async fn run_stream(
        &self,
        messages: &[ChatMessage],
        tx: &mpsc::Sender<StreamEvent>,
    ) -> Result<()> {
        let body = ChatRequest {
            model: &self.model,
            messages,
            stream: true,
            temperature: 0.3,
        };

        let url = format!("{BASE}/chat/completions");
        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .context("DeepSeek request failed")?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("DeepSeek HTTP {status}: {text}"));
        }

        let mut stream = resp.bytes_stream();
        let mut buf = String::new();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.context("stream chunk read")?;
            buf.push_str(&String::from_utf8_lossy(&chunk));

            loop {
                let Some(idx) = buf.find('\n') else { break };
                let line = buf[..idx].trim_end_matches('\r').to_string();
                buf.drain(..=idx);

                if line.is_empty() || line.starts_with(':') {
                    continue;
                }
                let Some(payload) = line.strip_prefix("data:") else {
                    continue;
                };
                let payload = payload.trim();
                if payload == "[DONE]" {
                    return Ok(());
                }
                match serde_json::from_str::<ChatChunk>(payload) {
                    Ok(c) => {
                        if let Some(delta) = c.choices.into_iter().next().and_then(|c| c.delta.content) {
                            if !delta.is_empty() {
                                if tx.send(StreamEvent::Delta(delta)).await.is_err() {
                                    return Ok(());
                                }
                            }
                        }
                    }
                    Err(_) => {
                        // Skip non-JSON keep-alives or partial frames silently.
                    }
                }
            }
        }
        Ok(())
    }
}
