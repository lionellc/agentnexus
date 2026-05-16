use std::{io::Read, thread, time::Duration};

use serde_json::{json, Value};

use super::*;

#[test]
fn parse_bedrock_event_stream_extracts_timeline_usage_and_text() {
    let bytes = [
        bedrock_frame(
            "messageStart",
            json!({ "messageStart": { "role": "assistant" } }),
        ),
        bedrock_frame(
            "contentBlockDelta",
            json!({
                "contentBlockDelta": { "delta": { "text": "pong" } }
            }),
        ),
        bedrock_frame(
            "messageStop",
            json!({ "messageStop": { "stopReason": "end_turn" } }),
        ),
        bedrock_frame(
            "metadata",
            json!({
                "metadata": {
                    "usage": { "inputTokens": 3, "outputTokens": 5, "totalTokens": 8 },
                    "metrics": { "latencyMs": 321 }
                }
            }),
        ),
    ]
    .concat();

    let events = bedrock::parse_event_stream_for_test(&bytes).expect("parse");
    let response = bedrock::response_from_events_for_test(events);

    assert_eq!(response.text, "pong");
    assert_eq!(response.first_metric_kind, FIRST_TOKEN);
    assert_eq!(response.finish_reason.as_deref(), Some("end_turn"));
    assert_eq!(
        response
            .usage
            .as_ref()
            .and_then(|value| value.get("outputTokens"))
            .and_then(Value::as_i64),
        Some(5)
    );
    let bedrock = response.bedrock.as_ref().expect("bedrock details");
    assert_eq!(bedrock.get("latencyMs").and_then(Value::as_i64), Some(321));
    assert_eq!(
        bedrock
            .get("eventCounts")
            .and_then(|value| value.get("contentBlockDelta"))
            .and_then(Value::as_i64),
        Some(1)
    );
}

#[test]
fn bedrock_stream_timestamps_events_while_reading() {
    let bytes = [
        bedrock_frame(
            "messageStart",
            json!({ "messageStart": { "role": "assistant" } }),
        ),
        bedrock_frame(
            "contentBlockDelta",
            json!({
                "contentBlockDelta": { "delta": { "text": "pong" } }
            }),
        ),
        bedrock_frame(
            "messageStop",
            json!({ "messageStop": { "stopReason": "end_turn" } }),
        ),
    ]
    .concat();
    let mut reader = SlowChunks::new(bytes, 28, Duration::from_millis(8));

    let response = bedrock::response_from_reader_for_test(&mut reader).expect("stream response");

    let first = response.first_token_ms.expect("first token");
    let completed = response.completed_ms.expect("completed");
    assert!(first < completed, "first={first} completed={completed}");
    let bedrock = response.bedrock.as_ref().expect("bedrock details");
    let timeline = bedrock
        .get("timeline")
        .and_then(Value::as_array)
        .expect("timeline");
    let first_event = timeline
        .first()
        .and_then(|item| item.get("observedMs"))
        .and_then(Value::as_i64)
        .expect("first event");
    let last_event = timeline
        .last()
        .and_then(|item| item.get("observedMs"))
        .and_then(Value::as_i64)
        .expect("last event");
    assert!(first_event <= first);
    assert!(last_event <= completed);
}

#[test]
fn parse_bedrock_event_stream_rejects_invalid_frame_length() {
    let mut bytes = bedrock_frame("messageStart", json!({ "messageStart": {} }));
    bytes[0] = 0;
    bytes[1] = 0;
    bytes[2] = 0;
    bytes[3] = 4;

    let result = bedrock::parse_event_stream_for_test(&bytes);

    assert!(result.is_err());
}

#[test]
fn bedrock_stream_exception_returns_failed_response_without_token() {
    let bytes = bedrock_frame(
        "modelStreamErrorException",
        json!({ "message": "upstream failed without secret" }),
    );
    let events = bedrock::parse_event_stream_for_test(&bytes).expect("parse");
    let response = bedrock::response_from_events_for_test(events);

    assert!(response
        .error_reason
        .as_deref()
        .unwrap_or_default()
        .contains("modelStreamErrorException"));
    assert!(!response.raw_excerpt.contains("bedrock-secret"));
}

struct SlowChunks {
    bytes: Vec<u8>,
    offset: usize,
    chunk_size: usize,
    delay: Duration,
}

fn bedrock_frame(event_type: &str, payload: Value) -> Vec<u8> {
    let mut headers = Vec::new();
    push_header(&mut headers, ":event-type", event_type);
    let payload = payload.to_string().into_bytes();
    let total_len = 12 + headers.len() + payload.len() + 4;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&(total_len as u32).to_be_bytes());
    bytes.extend_from_slice(&(headers.len() as u32).to_be_bytes());
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes.extend_from_slice(&headers);
    bytes.extend_from_slice(&payload);
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    bytes
}

fn push_header(bytes: &mut Vec<u8>, name: &str, value: &str) {
    bytes.push(name.len() as u8);
    bytes.extend_from_slice(name.as_bytes());
    bytes.push(7);
    bytes.extend_from_slice(&(value.len() as u16).to_be_bytes());
    bytes.extend_from_slice(value.as_bytes());
}

impl SlowChunks {
    fn new(bytes: Vec<u8>, chunk_size: usize, delay: Duration) -> Self {
        Self {
            bytes,
            offset: 0,
            chunk_size,
            delay,
        }
    }
}

impl Read for SlowChunks {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.offset >= self.bytes.len() {
            return Ok(0);
        }
        thread::sleep(self.delay);
        let size = self
            .chunk_size
            .min(buf.len())
            .min(self.bytes.len() - self.offset);
        buf[..size].copy_from_slice(&self.bytes[self.offset..self.offset + size]);
        self.offset += size;
        Ok(size)
    }
}
