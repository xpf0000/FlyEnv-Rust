use std::{
    collections::VecDeque,
    io::{self, Read},
    sync::{Arc, Mutex},
};

use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct TerminalBatch {
    pub data: String,
    #[serde(serialize_with = "flyenv_shared::wire::serialize")]
    pub next: u64,
    pub more: bool,
    pub truncated: bool,
    pub error: Option<String>,
    #[serde(rename = "postprocessError", skip_serializing_if = "Option::is_none")]
    pub postprocess_error: Option<String>,
    pub code: Option<u32>,
    pub finished: bool,
    pub canceled: bool,
    pub signal: Option<String>,
}

const RETAIN: usize = 2 * 1024 * 1024;
const BATCH: usize = 64 * 1024;

#[derive(Default)]
pub(crate) struct Output {
    frames: VecDeque<String>,
    first: u64,
    bytes: usize,
    pub eof: bool,
    pub error: Option<String>,
}

impl Output {
    pub(super) fn push(&mut self, frame: String) {
        if frame.is_empty() {
            return;
        }
        self.bytes += frame.len();
        self.frames.push_back(frame);
        while self.bytes > RETAIN {
            if let Some(old) = self.frames.pop_front() {
                self.bytes -= old.len();
                self.first += 1;
            }
        }
    }

    pub fn read(&self, after: u64, exit: Option<u32>, signal: Option<&str>) -> TerminalBatch {
        let end = self.first + self.frames.len() as u64;
        let start = after.clamp(self.first, end);
        let mut data = String::new();
        let mut next = start;
        for text in self.frames.iter().skip((start - self.first) as usize) {
            data.push_str(text);
            next += 1;
            if data.len() >= BATCH {
                break;
            }
        }
        let finished = self.eof && next == end;
        TerminalBatch {
            data,
            next,
            more: next < end,
            truncated: after < self.first,
            error: self.error.clone(),
            postprocess_error: None,
            code: exit,
            finished: finished && exit.is_some(),
            canceled: false,
            signal: signal.map(str::to_owned),
        }
    }
}

// PTY reads can split any UTF-8 character. Keep a partial scalar between
// reads so converting native bytes to the Terminal ref's JS strings is lossless.
#[derive(Clone, Copy)]
enum Boundary {
    More,
    End,
}

fn decode(bytes: &mut Vec<u8>, boundary: Boundary) -> String {
    let mut at = 0;
    let mut result = String::new();
    while at < bytes.len() {
        match std::str::from_utf8(&bytes[at..]) {
            Ok(text) => {
                result.push_str(text);
                at = bytes.len();
            }
            Err(error) => {
                let valid_end = at + error.valid_up_to();
                result.push_str(&String::from_utf8_lossy(&bytes[at..valid_end]));
                at = valid_end;
                match error.error_len() {
                    Some(len) => {
                        result.push(char::REPLACEMENT_CHARACTER);
                        at += len;
                    }
                    None => {
                        if matches!(boundary, Boundary::End) {
                            result.push(char::REPLACEMENT_CHARACTER);
                            at = bytes.len();
                        }
                        break;
                    }
                }
            }
        }
    }
    bytes.drain(..at);
    result
}

pub(crate) fn drain(mut reader: Box<dyn Read + Send>, output: Arc<Mutex<Output>>) {
    let mut buf = [0; 8192];
    let mut pending = Vec::new();
    loop {
        let read = reader.read(&mut buf);
        let (n, error) = match read {
            Ok(n) => (n, None),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            // Unix PTY masters may report EIO after the last slave closes.
            #[cfg(unix)]
            Err(e) if e.raw_os_error() == Some(nix::libc::EIO) => (0, None),
            Err(e) => (0, Some(e.to_string())),
        };
        pending.extend_from_slice(&buf[..n]);
        let text = decode(
            &mut pending,
            if n == 0 {
                Boundary::End
            } else {
                Boundary::More
            },
        );
        let mut state = output.lock().unwrap_or_else(|p| p.into_inner());
        state.push(text);
        if n == 0 {
            state.eof = true;
            state.error = error;
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_utf8_and_invalid_bytes() {
        let mut pending = vec![b'A', 0xe4];
        assert_eq!(decode(&mut pending, Boundary::More), "A");
        pending.extend([0xb8, 0xad, 0xff, 0xe4]);
        assert_eq!(decode(&mut pending, Boundary::More), "中�");
        assert_eq!(decode(&mut pending, Boundary::End), "�");
    }

    #[test]
    fn lagging_view_gets_truncation_and_can_catch_up() {
        let mut output = Output::default();
        for i in 0..300 {
            output.push(format!("{i}{}", "x".repeat(8192)));
        }
        let first = output.read(0, None, None);
        assert!(first.truncated);
        assert!(first.more);
        assert!(first.data.len() < BATCH + 8200);
    }
}
