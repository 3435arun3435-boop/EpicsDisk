use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// Scrubs bearer tokens, PINs, connection strings, PEM blocks, and hashes from logs/errors.
pub fn redact_control_plane_secrets(input: &str) -> String {
    let mut out = nexadesk_host_manager::redact_sensitive_text(input);
    // Scrub Bearer <token>
    out = scrub_keyword_value(&out, "Bearer ");
    // Scrub URI credentials such as postgres://user:pass@host or https://user:pass@host
    while let Some(scheme_end) = out.find("://") {
        let tail = &out[scheme_end + 3..];
        if let Some(at_pos) = tail.find('@') {
            if let Some(colon_pos) = tail[..at_pos].find(':') {
                let start_pass = scheme_end + 3 + colon_pos + 1;
                let end_pass = scheme_end + 3 + at_pos;
                out.replace_range(start_pass..end_pass, "<REDACTED>");
                continue;
            }
        }
        break;
    }
    // Scrub standalone pin= or proof= or nonce=
    for key in ["pairing_pin=", "admin_token=", "session_token=", "proof="] {
        out = scrub_keyword_value(&out, key);
    }
    out
}

fn scrub_keyword_value(text: &str, marker: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(idx) = rest.find(marker) {
        result.push_str(&rest[..idx + marker.len()]);
        let after = &rest[idx + marker.len()..];
        let tok_len = after
            .find(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '"' | '\''))
            .unwrap_or(after.len());
        result.push_str("<REDACTED>");
        rest = &after[tok_len..];
    }
    result.push_str(rest);
    result
}

pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

/// Fixed-window sliding rate limiter keyed by principal/endpoint group.
#[derive(Debug)]
pub struct RateLimiter {
    max_requests: u32,
    window_secs: u64,
    buckets: Mutex<HashMap<String, VecDeque<u64>>>,
}

impl RateLimiter {
    pub fn new(max_requests: u32, window_secs: u64) -> Self {
        Self {
            max_requests,
            window_secs,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    pub fn check_and_record(&self, key: &str, now_secs: u64) -> bool {
        let mut guard = self.buckets.lock().expect("rate limiter lock");
        let queue = guard.entry(key.to_string()).or_default();
        while let Some(&front) = queue.front() {
            if now_secs.saturating_sub(front) >= self.window_secs {
                queue.pop_front();
            } else {
                break;
            }
        }
        if queue.len() >= self.max_requests as usize {
            return false;
        }
        queue.push_back(now_secs);
        true
    }
}

/// Logs sanitized structured events through `tracing` without exposing secrets.
pub fn log_structured_event(
    event: &str,
    request_id: &str,
    correlation_id: &str,
    outcome: &str,
    detail: &str,
) {
    let safe_detail = redact_control_plane_secrets(detail);
    tracing::info!(
        event = event,
        request_id = request_id,
        correlation_id = correlation_id,
        outcome = outcome,
        detail = safe_detail.as_str()
    );
}
