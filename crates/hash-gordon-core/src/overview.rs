use std::collections::BTreeMap;

use crate::{Record, Status};

const RECENT_SECONDS: u64 = 86_400;
const LISTED: usize = 8;
const NAME_START: usize = 24;
const NAME_END: usize = 13;
// WHY: Windows refuses a longer tooltip on a taskbar icon
const TOOLTIP: usize = 63;

#[doc = include_str!("../docs/api/overview.md")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overview {
    #[doc = include_str!("../docs/api/overview_status.md")]
    pub status: Status,
    #[doc = include_str!("../docs/api/overview_why.md")]
    pub why: String,
    #[doc = include_str!("../docs/api/overview_recent.md")]
    pub recent: Vec<String>,
}

struct Answered {
    line: usize,
    status: Status,
    word: String,
    name: String,
}

impl Overview {
    #[doc = include_str!("../docs/api/overview_of.md")]
    #[must_use]
    pub fn of(log: &str, now: u64) -> Self {
        let answers = newest(log, now.saturating_sub(RECENT_SECONDS));
        let status = answers.iter().map(|one| one.status).max().unwrap_or_default();
        let why = why(&answers, status);
        let listed = answers.iter().take(LISTED);
        let recent = listed.map(|one| format!("{}  {}", one.word, one.name)).collect();
        Self { status, why, recent }
    }

    #[doc = include_str!("../docs/api/overview_instead.md")]
    #[must_use]
    pub fn instead(self, status: Status) -> Self {
        Self { status, why: phrase(status).to_owned(), ..self }
    }

    #[doc = include_str!("../docs/api/overview_headline.md")]
    #[must_use]
    pub fn headline(&self) -> String {
        format!("{}: {}", label(self.status), self.why)
    }

    #[doc = include_str!("../docs/api/overview_tooltip.md")]
    #[must_use]
    pub fn tooltip(&self) -> String {
        let whole = format!("Hash Gordon: {}\n{}", label(self.status), self.why);
        let mut room = TOOLTIP;
        let fits = |one: &char| room.checked_sub(one.len_utf16()).map(|left| room = left).is_some();
        whole.chars().take_while(fits).collect()
    }

    #[doc = include_str!("../docs/api/overview_text.md")]
    #[must_use]
    pub fn text(&self) -> String {
        let first = [self.tooltip().replace('\n', "\t"), self.headline()];
        let lines = first.iter().chain(&self.recent);
        lines.map(|line| [line.as_str(), "\n"].concat()).collect()
    }
}

// WHY: only the newest answer for a path counts, and the newest of them all is listed first
fn newest(log: &str, since: u64) -> Vec<Answered> {
    let records = log.split_inclusive('\n').filter_map(Record::read);
    let recent = records.filter(|record| record.at >= since).enumerate();
    let by_path: BTreeMap<String, Answered> = recent.filter_map(answered).collect();
    let mut answers: Vec<Answered> = by_path.into_values().collect();
    answers.sort_by_key(|one| std::cmp::Reverse(one.line));
    answers
}

fn answered((line, record): (usize, Record)) -> Option<(String, Answered)> {
    let status = said(&record.word);
    let path = record.stamp.path;
    let name = shortened(path.rsplit(['/', '\\']).next().unwrap_or_default());
    let answer = Answered { line, status, word: record.word, name };
    (status != Status::Idle).then_some((path, answer))
}

fn said(word: &str) -> Status {
    match word {
        "VERIFIED" => Status::Verified,
        "MATCHES" | "CORROBORATED" => Status::Matched,
        "UNVERIFIED" => Status::Unverified,
        "FAILED" | "MALWARE" | "ERROR" => Status::Failed,
        _ => Status::Idle,
    }
}

fn why(answers: &[Answered], status: Status) -> String {
    let mut behind = answers.iter().filter(|one| one.status == status);
    let Some(first) = behind.next() else { return phrase(status).to_owned() };
    let (name, more, phrase) = (&first.name, behind.count(), phrase(status));
    match more {
        0 => format!("{name}: {phrase}"),
        _ => format!("{name} and {more} more: {phrase}"),
    }
}

fn shortened(name: &str) -> String {
    let length = name.chars().count();
    if length <= NAME_START.saturating_add(NAME_END).saturating_add(3) {
        return name.to_owned();
    }
    let start = name.chars().take(NAME_START);
    let end = name.chars().skip(length.saturating_sub(NAME_END));
    start.chain("...".chars()).chain(end).collect()
}

// WHY: the word for each status and why a file or the program is in it
const SAID: [(Status, &str, &str); 7] = [
    (Status::Idle, "Ready", "no download checked in the last day"),
    (Status::Verified, "Verified", "signed and verified"),
    (Status::Matched, "Matched", "matches an unsigned source"),
    (Status::Unverified, "Unverified", "nothing confirms it"),
    (Status::Failed, "Failed", "failed a check"),
    (Status::Verifying, "Verifying", "a download is being checked"),
    (Status::Paused, "Paused", "nothing is checked until you resume"),
];

fn words(status: Status) -> (&'static str, &'static str) {
    let found = SAID.into_iter().find(|(one, _, _)| *one == status);
    found.map_or_default(|(_, label, phrase)| (label, phrase))
}

fn label(status: Status) -> &'static str {
    words(status).0
}

fn phrase(status: Status) -> &'static str {
    words(status).1
}
