use crate::{Algorithm, Fingerprint};

#[doc = include_str!("../docs/api/note.md")]
#[derive(Clone, Copy, Debug)]
pub struct Note<'a> {
    #[doc = include_str!("../docs/api/note_name.md")]
    pub name: &'a str,
    #[doc = include_str!("../docs/api/note_word.md")]
    pub word: &'a str,
    #[doc = include_str!("../docs/api/note_reason.md")]
    pub reason: &'a str,
    #[doc = include_str!("../docs/api/note_at.md")]
    pub at: u64,
    #[doc = include_str!("../docs/api/note_details.md")]
    pub details: &'a [String],
    #[doc = include_str!("../docs/api/note_file.md")]
    pub file: &'a Fingerprint,
}

const WARNING: &str =
    "Whoever can write this folder can write this file: check the download again to be sure.";

impl Note<'_> {
    #[doc = include_str!("../docs/api/note_text.md")]
    #[must_use]
    pub fn text(&self) -> String {
        let hashes = Algorithm::ALL.into_iter().map(|one| self.hash(one));
        self.said().into_iter().map(|line| comment(&line)).chain(hashes).collect()
    }

    fn said(&self) -> Vec<String> {
        let title = format!("Hash Gordon record of {}", self.name);
        let status = format!("status: {} - {}", self.word, self.reason);
        let checked = format!("checked: {}", dated(self.at));
        let mut lines = vec![title, status, checked];
        lines.extend_from_slice(self.details);
        lines.push(WARNING.to_owned());
        lines
    }

    fn hash(&self, one: Algorithm) -> String {
        let label = one.label().to_uppercase().replace("BLAKE2B", "BLAKE2b");
        format!("{label} ({}) = {}\n", plain(self.name), self.file.hex(one))
    }
}

fn plain(text: &str) -> String {
    text.replace(char::is_control, " ")
}

fn comment(line: &str) -> String {
    ["# ", &plain(line.trim_end()), "\n"].concat()
}

#[doc = include_str!("../docs/api/dated.md")]
#[must_use]
pub fn dated(seconds: u64) -> String {
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil(days);
    format!("{year:04}-{month:02}-{day:02} {} UTC", clock(rest))
}

fn clock(seconds: u64) -> String {
    format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60)
}

// WHY: the calendar from the count of days, by the 400 year cycle that starts in March of year 0
const fn civil(days: u64) -> (u64, u64, u64) {
    let since = days.saturating_add(719_468);
    let (era, day) = (since / 146_097, since % 146_097);
    let year = year_of_era(day);
    let in_year = day.saturating_sub(before_year(year));
    let shifted = in_year.saturating_mul(5).saturating_add(2) / 153;
    let before_month = shifted.saturating_mul(153).saturating_add(2) / 5;
    let first = in_year.saturating_sub(before_month).saturating_add(1);
    dated_from((year.saturating_add(era.saturating_mul(400)), shifted), first)
}

const fn year_of_era(day: u64) -> u64 {
    let leaps = day.saturating_sub(day / 1460).saturating_add(day / 36_524);
    leaps.saturating_sub(day / 146_096) / 365
}

const fn before_year(year: u64) -> u64 {
    year.saturating_mul(365).saturating_add(year / 4).saturating_sub(year / 100)
}

const fn dated_from((year, shifted): (u64, u64), day: u64) -> (u64, u64, u64) {
    let later = shifted >= 10;
    let month = if later { shifted.saturating_sub(9) } else { shifted.saturating_add(3) };
    (if later { year.saturating_add(1) } else { year }, month, day)
}
