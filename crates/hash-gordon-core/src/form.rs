use crate::{Records, Settings, Then};

#[doc = include_str!("../docs/api/decoded.md")]
#[must_use]
pub fn decoded(text: &str) -> Option<Vec<(String, String)>> {
    let pairs = text.split('&').filter(|pair| !pair.is_empty());
    let pair = |pair: &str| {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        Some((percent(name)?, percent(value)?))
    };
    pairs.map(pair).collect()
}

fn percent(text: &str) -> Option<String> {
    let mut bytes = text.bytes();
    let mut plain = Vec::new();
    while let Some(byte) = bytes.next() {
        plain.push(one(byte, &mut bytes)?);
    }
    String::from_utf8(plain).ok()
}

fn one(byte: u8, rest: &mut impl Iterator<Item = u8>) -> Option<u8> {
    match byte {
        b'+' => Some(b' '),
        b'%' => hex_byte(rest.next()?, rest.next()?),
        other => Some(other),
    }
}

fn hex_byte(high: u8, low: u8) -> Option<u8> {
    let digit = |byte| char::from(byte).to_digit(16);
    u8::try_from(digit(high)?.checked_mul(16)?.checked_add(digit(low)?)?).ok()
}

#[doc = include_str!("../docs/api/submitted.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Submitted {
    #[doc = include_str!("../docs/api/submitted_settings.md")]
    pub settings: Settings,
    #[doc = include_str!("../docs/api/submitted_autostart.md")]
    pub autostart: bool,
}

impl Submitted {
    #[doc = include_str!("../docs/api/submitted_read.md")]
    #[must_use]
    pub fn read(body: &str) -> Option<Self> {
        // WHY: a box that is not ticked is not sent at all
        let record = Records { keep: false, hide: false };
        let then = Then { record, scan: false, passes: false };
        let settings = Settings { online: false, then, ..Settings::default() };
        let mut submitted = Self { settings, autostart: false };
        let pairs = decoded(body)?;
        let all = pairs.iter().all(|(name, value)| submitted.set(name, value).is_some());
        all.then_some(submitted)
    }

    fn set(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "folders" => self.settings.folders = lines(value),
            "key" => self.settings.key = lines(value).into_iter().next(),
            "interval" => self.settings.interval = value.parse().ok().filter(|&one| one > 0)?,
            "settle" | "depth" => *self.count(name) = value.parse().ok()?,
            _ => return self.tick(name),
        }
        Some(())
    }

    const fn count(&mut self, name: &str) -> &mut u64 {
        if name.len() == 5 { &mut self.settings.depth } else { &mut self.settings.settle }
    }

    fn tick(&mut self, name: &str) -> Option<()> {
        match name {
            "detect" => self.settings.detect = true,
            "online" => self.settings.online = true,
            "paused" => self.settings.paused = true,
            "autostart" => self.autostart = true,
            _ => return self.tick_after(name),
        }
        Some(())
    }

    fn tick_after(&mut self, name: &str) -> Option<()> {
        match name {
            "record" => self.settings.then.record.keep = true,
            "hide" => self.settings.then.record.hide = true,
            "scan" => self.settings.then.scan = true,
            "passes" => self.settings.then.passes = true,
            _ => return None,
        }
        Some(())
    }
}

fn lines(value: &str) -> Vec<String> {
    let lines = value.lines().map(str::trim).filter(|line| !line.is_empty());
    lines.map(str::to_owned).collect()
}
