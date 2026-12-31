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
    #[doc = include_str!("../docs/api/settings_depth.md")]
    pub depth: u64,
    #[doc = include_str!("../docs/api/settings_then.md")]
    pub then: Then,
}

#[doc = include_str!("../docs/api/records.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Records {
    #[doc = include_str!("../docs/api/records_keep.md")]
    pub keep: bool,
    #[doc = include_str!("../docs/api/records_hide.md")]
    pub hide: bool,
}

#[doc = include_str!("../docs/api/then.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Then {
    #[doc = include_str!("../docs/api/settings_record.md")]
    pub record: Records,
    #[doc = include_str!("../docs/api/settings_scan.md")]
    pub scan: bool,
    #[doc = include_str!("../docs/api/settings_passes.md")]
    pub passes: bool,
}

impl Default for Settings {
    fn default() -> Self {
        let (folders, key) = (Vec::new(), None);
        let (detect, online, paused) = (false, false, false);
        let record = Records { keep: true, hide: true };
        let then = Then { record, scan: true, passes: true };
        let (interval, settle, depth) = (5, 30, 8);
        Self { folders, detect, online, paused, key, interval, settle, depth, then }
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
        fields.insert("depth".to_owned(), json!(self.depth));
        format!("{:#}\n", Value::Object(fields))
    }

    fn switches(&self) -> Map<String, Value> {
        let asked = [("detect", self.detect), ("online", self.online), ("paused", self.paused)];
        let Then { record, scan, passes } = self.then;
        let kept = [("record", record.keep), ("hide", record.hide)];
        let done = kept.into_iter().chain([("scan", scan), ("passes", passes)]);
        asked.into_iter().chain(done).map(|(name, on)| (name.to_owned(), Value::Bool(on))).collect()
    }

    fn set(&mut self, name: &str, value: &Value) -> Option<()> {
        match name {
            "folders" => self.folders = texts(value)?,
            "key" => return self.keyed(value),
            "interval" => self.interval = value.as_u64().filter(|&seconds| seconds > 0)?,
            "settle" | "depth" => *self.count(name) = value.as_u64()?,
            _ => return self.switch(name, value),
        }
        Some(())
    }

    const fn count(&mut self, name: &str) -> &mut u64 {
        if name.len() == 5 { &mut self.depth } else { &mut self.settle }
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
            _ => self.after(name)?,
        };
        *slot = value.as_bool()?;
        Some(())
    }

    fn after(&mut self, name: &str) -> Option<&mut bool> {
        match name {
            "record" => Some(&mut self.then.record.keep),
            "hide" => Some(&mut self.then.record.hide),
            "scan" => Some(&mut self.then.scan),
            "passes" => Some(&mut self.then.passes),
            _ => None,
        }
    }
}

fn texts(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|one| one.as_str().map(str::to_owned)).collect()
}
