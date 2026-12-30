#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

use hash_gordon_core::{Answer, CHANGED_HERE, Hashed, Hasher, History, Name, lists};
use serde_json::Value;
use wasm_bindgen::prelude::{JsValue, wasm_bindgen};

#[doc = include_str!("../docs/error.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[doc = include_str!("../docs/error_unhashed.md")]
    #[error("the file was not hashed, or has no usable name")]
    Unhashed,
    #[doc = include_str!("../docs/error_damaged.md")]
    #[error("line {0} of the history is damaged")]
    Damaged(usize),
}

// WHY: the browser is thrown the message itself
impl From<Error> for JsValue {
    fn from(error: Error) -> Self {
        Self::from_str(&error.to_string())
    }
}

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
    pub fn judge(self, history: &str) -> Result<String, Error> {
        let hashed = self.hashed.ok_or(Error::Unhashed)?;
        let mut history = read(history)?;
        let answer = hashed.judge(&mut history);
        Ok(judged(&answer, &history))
    }
}

fn read(history: &str) -> Result<History, Error> {
    History::parse(history).map_err(|bad| Error::Damaged(bad.0))
}

fn judged(answer: &Answer, history: &History) -> String {
    let (changed, kept) = (answer.reason == CHANGED_HERE, Value::from(history.to_text()));
    format!(r#"{{"answer":{},"history":{kept},"changed":{changed}}}"#, answer.to_json())
}

#[doc = include_str!("../docs/forgotten.md")]
#[wasm_bindgen]
pub fn forgotten(history: &str, name: &str) -> Result<String, Error> {
    let mut history = read(history)?;
    if let Some(name) = Name::new(name) {
        history.forget(&name);
    }
    Ok(history.to_text())
}

#[doc = include_str!("../docs/describes.md")]
#[wasm_bindgen]
#[must_use]
pub fn describes(candidate: &str, name: &str) -> bool {
    lists(candidate, name)
}

#[cfg(test)]
mod tests;
