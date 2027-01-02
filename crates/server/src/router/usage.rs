//! What an answer used, counted as its bytes go by: the Anthropic fields and the OpenAI fields, streaming or whole.
//!
//! A stream gives some counts at its start and some at its end, so the newest number of each field is kept. A count is
//! used only when the answer says that it ended and both sides are there, as the runner's proxy counts its model.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::access::Door;

/// The longest line of a stream that is held to find its usage.
const MOST_LINE: usize = 4 * 1024 * 1024;
/// The fields of an Anthropic answer that add to its tokens.
const ANTHROPIC: [&str; 4] =
    ["input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens", "output_tokens"];

/// What one answer used: input tokens (cached input included), and output tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tokens {
    /// Input tokens, including tokens read from or written to the cache.
    pub(crate) tokens_in: u64,
    /// Output tokens.
    pub(crate) tokens_out: u64,
}

/// Reads the usage out of an answer of one door, as the bytes go by.
pub(crate) struct UsageReader {
    door: Door,
    stream: bool,
    held: Vec<u8>,
    found: BTreeMap<&'static str, u64>,
    /// Whether the answer says that it ended: `message_stop` or `[DONE]`, or any JSON answer.
    ended: bool,
    lost: bool,
}

impl UsageReader {
    /// A reader for one answer: a stream or a whole JSON body.
    pub(crate) fn new(door: Door, stream: bool) -> Self {
        Self { door, stream, held: Vec::new(), found: BTreeMap::new(), ended: !stream, lost: false }
    }

    /// Takes the next bytes of the answer.
    pub(crate) fn read(&mut self, part: &[u8]) {
        self.held.extend_from_slice(part);
        if self.stream {
            self.lines(false);
            if self.held.len() > MOST_LINE {
                self.lost = true;
                self.held.clear();
            }
        }
    }

    /// Gives what the answer used, if it came whole and says both counts.
    pub(crate) fn finish(mut self, whole: bool) -> Option<Tokens> {
        if !whole {
            return None;
        }
        if self.stream {
            self.lines(true);
        } else {
            let all = std::mem::take(&mut self.held);
            if let Ok(value) = serde_json::from_slice::<Value>(&all) {
                self.take(&value);
                self.ended = true;
            }
        }
        if self.lost {
            return None;
        }
        let has = |field: &str| self.found.contains_key(field);
        match self.door {
            Door::Anthropic => {
                let good = self.ended && has("input_tokens") && has("output_tokens");
                good.then(|| Tokens {
                    tokens_in: ["input_tokens", "cache_read_input_tokens", "cache_creation_input_tokens"]
                        .iter()
                        .map(|field| self.found.get(field).copied().unwrap_or(0))
                        .fold(0_u64, u64::saturating_add),
                    tokens_out: self.found.get("output_tokens").copied().unwrap_or(0),
                })
            }
            Door::OpenAi => {
                let good = self.ended && has("prompt_tokens") && has("completion_tokens");
                good.then(|| Tokens {
                    tokens_in: self.found.get("prompt_tokens").copied().unwrap_or(0),
                    tokens_out: self.found.get("completion_tokens").copied().unwrap_or(0),
                })
            }
        }
    }

    /// Reads the complete lines, and at the end a line that has no newline.
    fn lines(&mut self, at_end: bool) {
        loop {
            let Some(end) = self.held.iter().position(|byte| *byte == b'\n') else {
                if at_end && !self.held.is_empty() {
                    let rest = std::mem::take(&mut self.held);
                    self.line(&rest);
                }
                return;
            };
            let line: Vec<u8> = self.held.drain(..=end).collect();
            self.line(&line);
        }
    }

    /// Reads one line of a stream: only a `data:` line says anything about the usage.
    fn line(&mut self, line: &[u8]) {
        let line = line.strip_suffix(b"\n").unwrap_or(line);
        let line = line.strip_suffix(b"\r").unwrap_or(line);
        let Some(data) = line.strip_prefix(b"data:") else { return };
        let data = trim_start(data);
        if data == b"[DONE]" {
            self.ended = true;
            return;
        }
        if let Ok(value) = serde_json::from_slice::<Value>(data) {
            self.take(&value);
        }
    }

    fn take(&mut self, value: &Value) {
        match self.door {
            Door::Anthropic => {
                self.ended |= value["type"] == "message_stop";
                for usage in [&value["usage"], &value["message"]["usage"]] {
                    for field in ANTHROPIC {
                        if let Some(number) = usage[field].as_u64() {
                            self.found.insert(field, number);
                        }
                    }
                }
            }
            Door::OpenAi => {
                // A stream sends its counts in one last piece, when the provider is asked to include them.
                for usage in [&value["usage"], &value["response"]["usage"]] {
                    let Some(prompt) = usage["prompt_tokens"].as_u64() else { continue };
                    let Some(completion) = usage["completion_tokens"].as_u64() else { continue };
                    self.found.insert("prompt_tokens", prompt);
                    self.found.insert("completion_tokens", completion);
                    self.ended = true;
                }
            }
        }
    }
}

/// The bytes of a line or of a value without the spaces at its front.
fn trim_start(mut bytes: &[u8]) -> &[u8] {
    while let [b' ' | b'\t', rest @ ..] = bytes {
        bytes = rest;
    }
    bytes
}
