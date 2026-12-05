//! `ChatProvider` implementations: two real streaming HTTP clients and an
//! offline stub for demos.

use std::future::Future;
use std::pin::Pin;

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;

/// Boxed future used by the object-safe [`ChatProvider`] trait.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

impl ChatMessage {
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user".into(),
            content: content.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChatRequest {
    pub prompt: String,
    pub history: Vec<ChatMessage>,
}

impl ChatRequest {
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            history: Vec::new(),
        }
    }
}

/// One streamed piece of an answer. The final chunk carries `done: true`.
#[derive(Debug, Clone, Serialize)]
pub struct ChatChunk {
    pub text: String,
    pub done: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum AiError {
    #[error("http error: {0}")]
    Http(String),
    #[error("provider returned {status}: {body}")]
    Status { status: u16, body: String },
    #[error("no API key configured for provider {0}")]
    KeyMissing(String),
    #[error("chat stream closed by consumer")]
    Closed,
}

pub type AiResult<T> = Result<T, AiError>;

impl From<reqwest::Error> for AiError {
    fn from(e: reqwest::Error) -> Self {
        AiError::Http(e.to_string())
    }
}

/// Streams a chat completion into `tx`. Implementations must send a final
/// chunk with `done: true` on success.
pub trait ChatProvider: Send + Sync {
    fn name(&self) -> &str;
    fn stream(
        &self,
        req: ChatRequest,
        tx: UnboundedSender<ChatChunk>,
    ) -> BoxFuture<'_, AiResult<()>>;
}

fn messages_for(req: &ChatRequest) -> Vec<ChatMessage> {
    let mut msgs = req.history.clone();
    msgs.push(ChatMessage::user(&req.prompt));
    msgs
}

/// Buffer a byte stream, invoking `on_line` for each complete `\n`-terminated
/// line (shared plumbing for both streaming providers).
async fn for_each_line<I, S>(
    mut stream: S,
    mut on_line: impl FnMut(&[u8]) -> AiResult<()>,
) -> AiResult<()>
where
    S: futures_util::Stream<Item = Result<I, reqwest::Error>> + Unpin,
    I: AsRef<[u8]>,
{
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        buf.extend_from_slice(chunk.as_ref());
        while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            on_line(&line)?;
        }
    }
    if !buf.is_empty() {
        on_line(&buf)?;
    }
    Ok(())
}

async fn send_done(tx: &UnboundedSender<ChatChunk>) -> AiResult<()> {
    tx.send(ChatChunk {
        text: String::new(),
        done: true,
    })
    .map_err(|_| AiError::Closed)
}

/// Any endpoint that speaks the OpenAI `POST {base}/chat/completions` SSE
/// protocol (OpenAI, OpenRouter, LM Studio, vLLM, ...).
pub struct OpenAiCompat {
    pub base_url: String,
    pub api_key: Option<String>,
    pub model: String,
}

impl OpenAiCompat {
    fn url(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }
}

impl ChatProvider for OpenAiCompat {
    fn name(&self) -> &str {
        "openai-compat"
    }

    fn stream(
        &self,
        req: ChatRequest,
        tx: UnboundedSender<ChatChunk>,
    ) -> BoxFuture<'_, AiResult<()>> {
        Box::pin(async move {
            let client = reqwest::Client::new();
            let mut call = client.post(self.url()).json(&serde_json::json!({
                "model": self.model,
                "messages": messages_for(&req),
                "stream": true,
            }));
            if let Some(key) = &self.api_key {
                call = call.bearer_auth(key);
            }
            let resp = call.send().await?;
            let status = resp.status();
            if !status.is_success() {
                let body = resp.text().await.unwrap_or_default();
                return Err(AiError::Status {
                    status: status.as_u16(),
                    body,
                });
            }
            let mut closed = false;
            for_each_line(resp.bytes_stream(), |line| {
                if closed {
                    return Ok(());
                }
                let text = String::from_utf8_lossy(line).to_string();
                if let Some(ev) = crate::sse::parse_sse_line(&text) {
                    if ev.done {
                        closed = true;
                        return Ok(());
                    }
                    if let Some(json) = ev.data {
                        if let Some(delta) = crate::sse::extract_openai_delta(&json) {
                            if !delta.is_empty() {
                                tx.send(ChatChunk {
                                    text: delta,
                                    done: false,
                                })
                                .map_err(|_| AiError::Closed)?;
                            }
                        }
                    }
                }
                Ok(())
            })
            .await?;
            send_done(&tx).await
        })
    }
}

/// Local Ollama server: `POST {base}/api/chat`, NDJSON stream.
pub struct Ollama {
    pub base_url: String,
    pub model: String,
}

impl Ollama {
    fn url(&self) -> String {
        format!("{}/api/chat", self.base_url.trim_end_matches('/'))
    }
}

impl ChatProvider for Ollama {
    fn name(&self) -> &str {
        "ollama"
    }

    fn stream(
        &self,
        req: ChatRequest,
        tx: UnboundedSender<ChatChunk>,
    ) -> BoxFuture<'_, AiResult<()>> {
        Box::pin(async move {
            let client = reqwest::Client::new();
            let resp = client
                .post(self.url())
                .json(&serde_json::json!({
                    "model": self.model,
                    "messages": messages_for(&req),
                    "stream": true,
                }))
                .send()
                .await?;
            let status = resp.status();
            if !status.is_success() {
                let body = resp.text().await.unwrap_or_default();
                return Err(AiError::Status {
                    status: status.as_u16(),
                    body,
                });
            }
            for_each_line(resp.bytes_stream(), |line| {
                let text = String::from_utf8_lossy(line).to_string();
                if let Some(delta) = crate::sse::extract_ollama_delta(&text) {
                    if !delta.is_empty() {
                        tx.send(ChatChunk {
                            text: delta,
                            done: false,
                        })
                        .map_err(|_| AiError::Closed)?;
                    }
                }
                Ok(())
            })
            .await?;
            send_done(&tx).await
        })
    }
}

/// Offline demo provider: echoes canned markdown so the whole chat surface
/// works with no network and no keys.
pub struct StubProvider;

impl ChatProvider for StubProvider {
    fn name(&self) -> &str {
        "stub"
    }

    fn stream(
        &self,
        req: ChatRequest,
        tx: UnboundedSender<ChatChunk>,
    ) -> BoxFuture<'_, AiResult<()>> {
        Box::pin(async move {
            let prompt = req.prompt.clone();
            let chunks = [
                format!("**You said:** {prompt}\n\n"),
                "This is the **stub provider** — ".into(),
                "canned markdown for offline demos.\n".into(),
                "- no network\n- no keys\n- same `ChatChunk` contract\n".into(),
            ];
            for text in chunks {
                tx.send(ChatChunk { text, done: false })
                    .map_err(|_| AiError::Closed)?;
            }
            send_done(&tx).await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn stub_provider_streams_chunks_and_done_flag() {
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
        StubProvider
            .stream(ChatRequest::new("hello"), tx)
            .await
            .unwrap();

        let mut texts = Vec::new();
        let mut saw_done = false;
        while let Some(c) = rx.recv().await {
            if c.done {
                assert!(c.text.is_empty());
                saw_done = true;
                break;
            }
            texts.push(c.text);
        }
        assert!(texts.len() >= 3, "expected at least 3 content chunks");
        assert!(saw_done, "final done chunk missing");
        let joined: String = texts.concat();
        assert!(joined.contains("stub provider"));
        assert!(joined.contains("hello"));
    }

    #[test]
    fn history_is_prepended_to_prompt() {
        let req = ChatRequest {
            prompt: "next".into(),
            history: vec![ChatMessage {
                role: "user".into(),
                content: "first".into(),
            }],
        };
        let msgs = messages_for(&req);
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[1].content, "next");
    }
}
