use serde_json::{Map, Value, json};

#[doc = include_str!("../docs/api/settings.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    #[doc = include_str!("../docs/api/settings_folders.md")]
    pub folders: Vec<String>,
    #[doc = include_str!("../docs/api/settings_detect.md")]
    pub detect: bool,
    #[doc = include_str!("../docs/api/settings_online.md")]
    pub online: bool,
    #[doc = include_str!("../docs/api/settings_paused.md")]
    pub paused: bool,
    #[doc = include_str!("../docs/api/settings_key.md")]
    pub key: Option<String>,
    #[doc = include_str!("../docs/api/settings_interval.md")]
    pub interval: u64,
    #[doc = include_str!("../docs/api/settings_settle.md")]
    pub settle: u64,
}

impl Default for Settings {
    fn default() -> Self {
        let (folders, key) = (Vec::new(), None);
        let (detect, online, paused) = (false, false, false);
        Self { folders, detect, online, paused, key, interval: 5, settle: 30 }
    }
}

impl Settings {
    #[doc = include_str!("../docs/api/settings_parse.md")]
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let value: Value = serde_json::from_str(text).ok()?;
        let fields = value.as_object()?;
        let mut settings = Self::default();
        let read = fields.iter().all(|(name, value)| settings.set(name, value).is_some());
        read.then_some(settings)
    }

    #[doc = include_str!("../docs/api/settings_to_text.md")]
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut fields = self.switches();
        fields.insert("folders".to_owned(), json!(self.folders));
        fields.insert("key".to_owned(), json!(self.key));
        fields.insert("interval".to_owned(), json!(self.interval));
        fields.insert("settle".to_owned(), json!(self.settle));
        format!("{:#}\n", Value::Object(fields))
    }

    fn switches(&self) -> Map<String, Value> {
        let named = [("detect", self.detect), ("online", self.online), ("paused", self.paused)];
        named.into_iter().map(|(name, on)| (name.to_owned(), Value::Bool(on))).collect()
    }

    fn set(&mut self, name: &str, value: &Value) -> Option<()> {
        match name {
            "folders" => self.folders = texts(value)?,
            "key" => return self.keyed(value),
            "interval" => self.interval = value.as_u64().filter(|&seconds| seconds > 0)?,
            "settle" => self.settle = value.as_u64()?,
            _ => return self.switch(name, value),
        }
        Some(())
    }

    fn keyed(&mut self, value: &Value) -> Option<()> {
        self.key = match value {
            Value::Null => None,
            _ => Some(value.as_str()?.to_owned()),
        };
        Some(())
    }

    fn switch(&mut self, name: &str, value: &Value) -> Option<()> {
        let slot = match name {
            "detect" => &mut self.detect,
            "online" => &mut self.online,
            "paused" => &mut self.paused,
            _ => return None,
        };
        *slot = value.as_bool()?;
        Some(())
    }
}

fn texts(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|one| one.as_str().map(str::to_owned)).collect()
}
