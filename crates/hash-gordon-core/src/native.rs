use serde_json::{Value, json};

use crate::Digest;

#[doc = include_str!("../docs/api/native_name.md")]
pub const NATIVE_NAME: &str = "hash_gordon";

#[doc = include_str!("../docs/api/extension_id.md")]
pub const EXTENSION_ID: &str = "hash-gordon@hash-gordon";

#[doc = include_str!("../docs/api/native_manifest.md")]
#[must_use]
pub fn native_manifest(host: &str) -> String {
    let value = json!({
        "name": NATIVE_NAME, "description": "Hash Gordon download verifier",
        "path": host, "type": "stdio", "allowed_extensions": [EXTENSION_ID],
    });
    format!("{value:#}\n")
}

#[doc = include_str!("../docs/api/message.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    #[doc = include_str!("../docs/api/message_verify.md")]
    Verify {
        #[doc = include_str!("../docs/api/message_file.md")]
        file: String,
        #[doc = include_str!("../docs/api/message_url.md")]
        url: Option<String>,
        #[doc = include_str!("../docs/api/message_expect.md")]
        expect: Option<String>,
    },
    #[doc = include_str!("../docs/api/message_status.md")]
    Status,
}

impl Message {
    #[doc = include_str!("../docs/api/message_parse.md")]
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let value: Value = serde_json::from_slice(bytes).ok()?;
        match value.get("type")?.as_str()? {
            "status" => Some(Self::Status),
            "verify" => verify(&value),
            _ => None,
        }
    }
}

fn verify(value: &Value) -> Option<Message> {
    let file = value.get("file")?.as_str()?.to_owned();
    let url = value.get("url").and_then(Value::as_str);
    let url = url.filter(|url| url.starts_with("https://")).map(str::to_owned);
    let expect = value.get("expect").and_then(Value::as_str);
    let expect = expect.filter(|sum| Digest::parse(sum).is_some()).map(str::to_owned);
    Some(Message::Verify { file, url, expect })
}

#[doc = include_str!("../docs/api/answer.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    #[doc = include_str!("../docs/api/answer_file.md")]
    pub file: String,
    #[doc = include_str!("../docs/api/answer_word.md")]
    pub word: String,
    #[doc = include_str!("../docs/api/answer_reason.md")]
    pub reason: String,
    #[doc = include_str!("../docs/api/answer_sha256.md")]
    pub sha256: String,
    #[doc = include_str!("../docs/api/answer_sources.md")]
    pub sources: Vec<String>,
    #[doc = include_str!("../docs/api/answer_alarm.md")]
    pub alarm: bool,
}

impl Answer {
    #[doc = include_str!("../docs/api/answer_to_json.md")]
    #[must_use]
    pub fn to_json(&self) -> String {
        let Self { file, word, reason, sha256, sources, alarm } = self;
        let value = json!({
            "file": file, "word": word, "reason": reason,
            "sha256": sha256, "sources": sources, "alarm": alarm,
        });
        value.to_string()
    }
}
