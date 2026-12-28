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
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let in_year = day - (365 * year + year / 4 - year / 100);
    let shifted = (5 * in_year + 2) / 153;
    let first = in_year - (153 * shifted + 2) / 5 + 1;
    dated_from((year + era * 400, shifted), first)
}

const fn dated_from((year, shifted): (u64, u64), day: u64) -> (u64, u64, u64) {
    if shifted < 10 { (year, shifted + 3, day) } else { (year + 1, shifted - 9, day) }
}
