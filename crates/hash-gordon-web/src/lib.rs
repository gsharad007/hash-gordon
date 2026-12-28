#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use hash_gordon_core::{Answer, Hashed, Hasher, History, Name, lists};
use serde_json::{Value, json};
use wasm_bindgen::prelude::wasm_bindgen;

#[doc = include_str!("../docs/check.md")]
#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct Check {
    hasher: Hasher,
    hashed: Option<Hashed>,
}

#[wasm_bindgen]
impl Check {
    #[doc = include_str!("../docs/new.md")]
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[doc = include_str!("../docs/update.md")]
    pub fn update(&mut self, piece: &[u8]) {
        self.hasher.update(piece);
    }

    #[doc = include_str!("../docs/finish.md")]
    pub fn finish(&mut self, name: &str) {
        let print = core::mem::take(&mut self.hasher).finish();
        self.hashed = Name::new(name).map(|name| Hashed::new(print, name));
    }

    #[doc = include_str!("../docs/ask.md")]
    pub fn ask(&mut self, url: &str) -> String {
        let Some(hashed) = &mut self.hashed else { return "[]".to_owned() };
        let asked = hashed.ask((!url.is_empty()).then_some(url));
        Value::from_iter(asked.iter().map(|query| query.url.clone())).to_string()
    }

    #[doc = include_str!("../docs/answered.md")]
    pub fn answered(&mut self, number: usize, body: &str) {
        if let Some(hashed) = &mut self.hashed {
            hashed.answered(number, Ok(Some(body)));
        }
    }

    #[doc = include_str!("../docs/absent.md")]
    pub fn absent(&mut self, number: usize) {
        if let Some(hashed) = &mut self.hashed {
            hashed.answered(number, Ok(None));
        }
    }

    #[doc = include_str!("../docs/unanswered.md")]
    pub fn unanswered(&mut self, number: usize, why: &str) {
        if let Some(hashed) = &mut self.hashed {
            hashed.answered(number, Err(why));
        }
    }

    #[doc = include_str!("../docs/listed.md")]
    pub fn listed(&mut self, label: &str, bytes: &[u8]) {
        if let Some(hashed) = &mut self.hashed {
            hashed.listed(label, bytes);
        }
    }

    #[doc = include_str!("../docs/judge.md")]
    pub fn judge(self, history: &str) -> Result<String, String> {
        let hashed = self.hashed.ok_or("the file was not hashed, or has no usable name")?;
        let mut history = History::parse(history)
            .map_err(|bad| format!("line {} of the history is damaged", bad.0))?;
        let answer = hashed.judge(&mut history);
        Ok(judged(&answer, &history))
    }
}

fn judged(answer: &Answer, history: &History) -> String {
    let answer: Value = serde_json::from_str(&answer.to_json()).unwrap_or_default();
    json!({ "answer": answer, "history": history.to_text() }).to_string()
}

#[doc = include_str!("../docs/describes.md")]
#[wasm_bindgen]
#[must_use]
pub fn describes(candidate: &str, name: &str) -> bool {
    lists(candidate, name)
}

#[cfg(test)]
mod tests;
