//! Per-turn output throughput, not an estimate of model decoding speed.
use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Rate {
    pub tokens: u64,
    millis: u64,
}

impl Rate {
    pub(crate) fn new(tokens: u64, millis: u64) -> Option<Self> {
        (tokens > 0 && millis > 0).then_some(Self { tokens, millis })
    }

    pub(crate) fn per_second(self) -> f64 {
        self.tokens as f64 * 1000.0 / self.millis as f64
    }
}

pub(crate) struct Sample {
    pub codex: bool,
    pub session: String,
    pub file: Option<String>,
    pub turn: Option<String>,
    pub received: u64,
    pub finished: bool,
}

impl Sample {
    pub(crate) fn read(&self) -> Option<Rate> {
        if !crate::session::valid_uuid(&self.session) {
            return None;
        }
        let root = if self.codex {
            super::codex_config_dir()?.join("sessions")
        } else {
            super::claude_config_dir()?.join("projects")
        };
        let path = match self.file.as_deref() {
            Some(file) => PathBuf::from(file),
            None if self.codex => rollout(&root, &self.session)?,
            None => return None,
        };
        let path = checked_path(&root, &path, &self.session, self.codex)?;
        let mut file = File::open(path).ok()?;
        let len = file.metadata().ok()?.len();
        // Never extrapolate a partial turn when its start has fallen outside the tail.
        let limit = if self.finished { 8 << 20 } else { 1 << 20 };
        let start = len.saturating_sub(limit);
        file.seek(SeekFrom::Start(start)).ok()?;
        let mut bytes = Vec::new();
        file.take(len - start).read_to_end(&mut bytes).ok()?;
        let tail = if start == 0 {
            &bytes[..]
        } else {
            &bytes[bytes.iter().position(|&b| b == b'\n')? + 1..]
        };
        if self.codex { self.codex_rate(tail) } else { self.claude_rate(tail) }
    }

    fn codex_rate(&self, tail: &[u8]) -> Option<Rate> {
        let mut latest = None;
        let mut baseline = None;
        let mut complete = None;
        for line in tail.rsplit(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            let record: Value = serde_json::from_slice(line).ok()?;
            if record["type"] != "event_msg" {
                continue;
            }
            let p = &record["payload"];
            match p["type"].as_str()? {
                "task_complete" => {
                    if !self.finished || complete.is_some() || latest.is_some() {
                        return None;
                    }
                    complete =
                        Some((p["turn_id"].as_str()?.to_owned(), p["duration_ms"].as_u64()?));
                    if self.turn.is_none() && timestamp(&record)?.abs_diff(self.received) > 30_000 {
                        return None;
                    }
                },
                "turn_aborted" => return None,
                "token_count" if !p["info"].is_null() => {
                    let info = &p["info"];
                    let total = info["total_token_usage"]["output_tokens"].as_u64()?;
                    latest.get_or_insert(total);
                    // Multiple records can repeat the same cumulative snapshot.
                    baseline =
                        total.checked_sub(info["last_token_usage"]["output_tokens"].as_u64()?);
                },
                "task_started" => {
                    let id = p["turn_id"].as_str()?;
                    if self.turn.as_deref().is_some_and(|expected| expected != id) {
                        return None;
                    }
                    let elapsed = match complete {
                        Some((end_id, duration)) if end_id == id => duration,
                        // Native Stop may arrive before Codex writes task_complete.
                        None if self.turn.is_some() => {
                            self.received.checked_sub(timestamp(&record)?)?
                        },
                        _ => return None,
                    };
                    return Rate::new(latest?.checked_sub(baseline?)?, elapsed);
                },
                _ => {},
            }
        }
        None
    }

    fn claude_rate(&self, tail: &[u8]) -> Option<Rate> {
        let mut counts = HashMap::new();
        let mut last = None;
        for line in tail.rsplit(|b| *b == b'\n').filter(|l| !l.is_empty()) {
            let record: Value = serde_json::from_slice(line).ok()?;
            if record["isSidechain"] == true || record["sessionId"] != self.session {
                continue;
            }
            let message = &record["message"];
            if record["type"] == "assistant" {
                let Some(tokens) = message["usage"]["output_tokens"].as_u64() else { continue };
                last.get_or_insert(timestamp(&record)?);
                counts.entry(message["id"].as_str()?.to_owned()).or_insert(tokens);
            } else if record["type"] == "user"
                && record["isMeta"] != true
                && record.get("toolUseResult").is_none()
                && (message["content"].is_string()
                    || message["content"]
                        .as_array()
                        .is_some_and(|parts| parts.iter().any(|p| p["type"] == "text")))
            {
                if let Some(prompt) = &self.turn {
                    if record["promptId"] != *prompt {
                        return None;
                    }
                } else if self.received.abs_diff(last?) > 60_000 {
                    return None;
                }
                let tokens = counts.into_values().try_fold(0u64, u64::checked_add)?;
                return Rate::new(tokens, self.received.checked_sub(timestamp(&record)?)?);
            }
        }
        None
    }
}

fn timestamp(record: &Value) -> Option<u64> {
    DateTime::parse_from_rfc3339(record["timestamp"].as_str()?)
        .ok()?
        .timestamp_millis()
        .try_into()
        .ok()
}

fn checked_path(root: &Path, path: &Path, session: &str, codex: bool) -> Option<PathBuf> {
    if !path.starts_with(root) || path.components().any(|c| c == std::path::Component::ParentDir) {
        return None;
    }
    let path = path.canonicalize().ok()?;
    if !path.starts_with(root.canonicalize().ok()?) || !path.is_file() {
        return None;
    }
    let matches = if codex {
        crate::session::codex_rollout_id(path.to_str()?) == Some(session)
    } else {
        path.file_name()?.to_str()? == format!("{session}.jsonl")
    };
    matches.then_some(path)
}

// Legacy Codex notify only supplies a UUIDv7 thread ID. Inspect its creation
// date (and adjacent dates for timezone changes), never the entire history.
fn rollout(root: &Path, session: &str) -> Option<PathBuf> {
    let ms = i64::from_str_radix(&session.get(..13)?.replace('-', ""), 16).ok()?;
    let day = DateTime::from_timestamp_millis(ms)?.with_timezone(&Local).date_naive();
    for date in [Some(day), day.pred_opt(), day.succ_opt()].into_iter().flatten() {
        let dir = root.join(date.format("%Y/%m/%d").to_string());
        let Ok(entries) = dir.read_dir() else { continue };
        for entry in entries.take(2048).flatten() {
            let path = entry.path();
            if path.to_str().and_then(crate::session::codex_rollout_id) == Some(session) {
                return Some(path);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Sample {
        Sample {
            codex: true,
            session: "s".into(),
            file: None,
            turn: Some("t".into()),
            received: 3000,
            finished: true,
        }
    }

    #[test]
    fn codex_deltas_ignore_repeated_snapshots_and_prior_turns() {
        let log = br#"{"type":"event_msg","payload":{"type":"task_started","turn_id":"t"}}
{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"output_tokens":110},"last_token_usage":{"output_tokens":10}}}}
{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"output_tokens":110},"last_token_usage":{"output_tokens":10}}}}
{"type":"event_msg","payload":{"type":"token_count","info":{"total_token_usage":{"output_tokens":140},"last_token_usage":{"output_tokens":30}}}}
{"type":"event_msg","payload":{"type":"task_complete","turn_id":"t","duration_ms":2000}}
"#;
        let mut s = sample();
        assert_eq!(s.codex_rate(log), Rate::new(40, 2000));
        assert_eq!(s.codex_rate(log).unwrap().per_second(), 20.0);
        assert_eq!(s.codex_rate(&log[100..]), None);
        s.turn = Some("new".into());
        assert_eq!(s.codex_rate(log), None);
    }

    #[test]
    fn claude_deduplicates_content_blocks_and_ignores_sidechains() {
        let log = br#"{"type":"user","sessionId":"s","promptId":"t","timestamp":"1970-01-01T00:00:01Z","message":{"content":"go"}}
{"type":"assistant","sessionId":"s","timestamp":"1970-01-01T00:00:02Z","message":{"id":"a","usage":{"output_tokens":4}}}
{"type":"user","sessionId":"s","message":{"content":[{"type":"tool_result"}]}}
{"type":"assistant","sessionId":"s","timestamp":"1970-01-01T00:00:02Z","message":{"id":"a","usage":{"output_tokens":15}}}
{"type":"assistant","sessionId":"s","isSidechain":true,"message":{"id":"b","usage":{"output_tokens":30}}}
"#;
        let mut s = sample();
        assert_eq!(s.claude_rate(log), Rate::new(15, 2000));
        s.turn = Some("new".into());
        assert_eq!(s.claude_rate(log), None);
    }

    #[test]
    fn require_local_provider_root_and_matching_basename() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.jsonl");
        File::create(&path).unwrap();
        assert!(checked_path(dir.path(), &path, "s", false).is_some());
        assert!(checked_path(dir.path(), &path, "other", false).is_none());
        assert!(checked_path(&dir.path().join("projects"), &path, "s", false).is_none());
        assert_eq!(Rate::new(1, 0), None);
        assert_eq!(Rate::new(0, 1), None);
    }

    #[test]
    fn local_opencode_counts_are_not_remote_metrics() {
        let raw = b"pebrel-hook/1 source=opencode pane=42\n{\"kind\":\"done\",\"output_tokens\":30,\"duration_ms\":2000}";
        let event = crate::ai_hook::parse_envelope(raw).unwrap();
        assert_eq!(event.output_rate, Rate::new(30, 2000));
        assert!(
            crate::ai_hook::parse_remote_envelope(raw, Some(42)).unwrap().output_rate.is_none()
        );
    }
}
