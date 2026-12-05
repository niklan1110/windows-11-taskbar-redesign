//! Pure parsers for the streamed lines each provider emits.
//!
//! OpenAI-compatible endpoints speak SSE (`data: {...}` lines, terminated by
//! `data: [DONE]`); Ollama streams NDJSON (one JSON object per line). Both
//! arrive chunked, so callers buffer to newline boundaries and hand complete
//! lines to these functions.

use serde_json::Value;

/// A parsed SSE protocol line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    /// Payload of a `data:` frame, if this line carried one.
    pub data: Option<String>,
    /// True for the `data: [DONE]` sentinel.
    pub done: bool,
}

/// Parse one SSE line. Returns `None` for blanks, comments (`: ...`) and
/// unparseable input so callers can simply skip them.
pub fn parse_sse_line(line: &str) -> Option<SseEvent> {
    let line = line.trim_end_matches('\r').trim();
    if line.is_empty() || line.starts_with(':') {
        return None;
    }
    let field = line.strip_prefix("data:")?;
    let field = field.trim();
    if field == "[DONE]" {
        return Some(SseEvent {
            data: None,
            done: true,
        });
    }
    Some(SseEvent {
        data: Some(field.to_string()),
        done: false,
    })
}

/// Extract the assistant text delta from an OpenAI-compatible
/// `chat/completions` streaming chunk (`choices[0].delta.content`).
pub fn extract_openai_delta(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v.get("choices")?
        .get(0)?
        .get("delta")?
        .get("content")?
        .as_str()
        .map(|s| s.to_string())
}

/// Extract the text delta from an Ollama `/api/chat` NDJSON line
/// (`message.content`).
pub fn extract_ollama_delta(json: &str) -> Option<String> {
    let v: Value = serde_json::from_str(json).ok()?;
    v.get("message")?
        .get("content")?
        .as_str()
        .map(|s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sse_data_line_yields_payload() {
        let ev = parse_sse_line(r#"data: {"choices":[{"delta":{"content":"hi"}}]}"#).unwrap();
        assert_eq!(
            ev.data.as_deref(),
            Some(r#"{"choices":[{"delta":{"content":"hi"}}]}"#)
        );
        assert!(!ev.done);
    }

    #[test]
    fn sse_done_sentinel() {
        let ev = parse_sse_line("data: [DONE]").unwrap();
        assert!(ev.done);
        assert_eq!(ev.data, None);
    }

    #[test]
    fn sse_skips_blank_comment_and_foreign_lines() {
        assert!(parse_sse_line("").is_none());
        assert!(parse_sse_line(": keepalive").is_none());
        assert!(parse_sse_line("event: message").is_none());
        assert!(parse_sse_line("id: 42").is_none());
    }

    #[test]
    fn sse_tolerates_crlf_and_spacing() {
        let ev = parse_sse_line("data:  {\"a\":1}\r").unwrap();
        assert_eq!(ev.data.as_deref(), Some("{\"a\":1}"));
    }

    #[test]
    fn openai_delta_extraction() {
        let json = r#"{"choices":[{"index":0,"delta":{"content":"Hello "}}]}"#;
        assert_eq!(extract_openai_delta(json).as_deref(), Some("Hello "));
        // role-only first chunk has no content
        let json = r#"{"choices":[{"index":0,"delta":{"role":"assistant"}}]}"#;
        assert_eq!(extract_openai_delta(json), None);
        // malformed json is skipped, not an error
        assert_eq!(extract_openai_delta("not json"), None);
    }

    #[test]
    fn ollama_delta_extraction() {
        let json =
            r#"{"model":"llama3.1","message":{"role":"assistant","content":"Hi"},"done":false}"#;
        assert_eq!(extract_ollama_delta(json).as_deref(), Some("Hi"));
        let json =
            r#"{"model":"llama3.1","message":{"role":"assistant","content":""},"done":true}"#;
        assert_eq!(extract_ollama_delta(json).as_deref(), Some(""));
        assert_eq!(extract_ollama_delta("{"), None);
    }
}
