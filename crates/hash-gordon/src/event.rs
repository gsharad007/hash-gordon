#[doc = include_str!("../docs/api/event.md")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    #[doc = include_str!("../docs/api/event_settings.md")]
    Settings,
    #[doc = include_str!("../docs/api/event_log.md")]
    Log,
    #[doc = include_str!("../docs/api/event_scan.md")]
    Scan,
    #[doc = include_str!("../docs/api/event_pause.md")]
    Pause,
    #[doc = include_str!("../docs/api/event_autostart.md")]
    Autostart,
    #[doc = include_str!("../docs/api/event_quit.md")]
    Quit,
}

impl Event {
    #[doc = include_str!("../docs/api/event_parse.md")]
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        let found = WORDS.into_iter().find(|(name, _)| *name == word);
        found.map(|(_, event)| event)
    }
}

const WORDS: [(&str, Event); 6] = [
    ("settings", Event::Settings),
    ("log", Event::Log),
    ("scan", Event::Scan),
    ("pause", Event::Pause),
    ("autostart", Event::Autostart),
    ("quit", Event::Quit),
];
