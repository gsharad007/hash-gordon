use std::path::{Path, PathBuf};

use hash_gordon_core::{Moment, Stamp};

use super::log::logged;
use super::{SCAN_ASKED, Watch, folder, queue};
use crate::clock;
use crate::places::places;

impl Watch<'_> {
    pub(super) fn looked_over(&mut self) {
        if std::fs::remove_file(self.history.with_file_name(SCAN_ASKED)).is_ok() {
            self.everything();
        } else if self.due() {
            let ready = self.ready();
            self.queue.batches.extend(queue::Batch::new(ready));
        }
    }

    // WHY: a walk over every folder between two files of a backlog would cost more than the files
    fn due(&mut self) -> bool {
        let now = self.running.seconds();
        let waited = |then| now.saturating_sub(then) >= self.settings.interval;
        let due = self.queue.batches.is_empty() || self.queue.looked.is_none_or(waited);
        if due {
            self.queue.looked = Some(now);
        }
        due
    }

    fn everything(&mut self) {
        self.roots = self.rooted();
        // WHY: the folders count as known from here, so what arrives during the scan is new
        self.noted();
        let found = self.walked(&self.roots).into_iter();
        // WHY: what is still being written waits to be still, as any download does
        let (found, growing): (Vec<_>, Vec<_>) = found.partition(|stamp| self.still(stamp));
        self.tracker.skip(&found);
        self.unsee(growing);
        self.queue.batches = queue::Batch::new(found).into_iter().collect();
    }

    // WHY: no file is found empty, so a later look takes these up again, once they are still
    fn unsee(&mut self, growing: Vec<Stamp>) {
        let empty = growing.into_iter().map(|stamp| Stamp { size: 0, ..stamp });
        self.tracker.skip(&empty.collect::<Vec<_>>());
    }

    pub(super) fn rooted(&self) -> Vec<PathBuf> {
        places(&self.settings, self.outside.env).into_iter().map(|(_, folder)| folder).collect()
    }

    fn walked(&self, roots: &[PathBuf]) -> Vec<Stamp> {
        folder::all(roots.iter().map(PathBuf::as_path), self.settings.depth)
    }

    fn still(&self, stamp: &Stamp) -> bool {
        clock::seconds().abs_diff(stamp.modified) >= self.settings.settle
    }

    // WHY: what a folder already holds was not just downloaded; only a single look takes it all
    fn noted(&mut self) {
        self.deepened();
        let new = self.roots.iter().filter(|root| !self.covered(root));
        let new: Vec<PathBuf> = new.cloned().collect();
        if !self.wanted.once && !new.is_empty() {
            self.passed_over(&new);
        }
        self.queue.known.extend(new);
    }

    // WHY: a greater depth reaches files that were there all along, as a new folder would
    fn deepened(&mut self) {
        let before = std::mem::replace(&mut self.queue.depth, self.settings.depth);
        if self.settings.depth > before {
            self.queue.known.clear();
        }
    }

    // WHY: a folder inside a known one, within the depth looked into, was being watched already
    fn covered(&self, root: &Path) -> bool {
        let below = |one: &PathBuf| root.strip_prefix(one).map(|rest| rest.components().count());
        let within = |deep| u64::try_from(deep).is_ok_and(|deep| deep <= self.settings.depth);
        self.queue.known.iter().any(|one| below(one).is_ok_and(within))
    }

    // WHY: a folder that appears later may hold what arrived since the first look
    fn passed_over(&mut self, new: &[PathBuf]) {
        let began = self.queue.began;
        let mut found = self.walked(new);
        found.retain(|stamp| held_before(stamp.modified, began));
        found.retain(|stamp| !self.tracker.failed(&stamp.path));
        self.tracker.skip(&found);
        self.queue.began.get_or_insert_with(clock::seconds);
    }

    fn ready(&mut self) -> Vec<Stamp> {
        self.roots = self.rooted();
        self.noted();
        let found = self.walked(&self.roots);
        let moment = Moment { now: self.running.seconds(), settle: self.settings.settle };
        let ready = self.tracker.observe(moment, found);
        self.unanswered(ready)
    }

    // WHY: the browser may have answered with a pasted SHA-256, which this check would not have
    fn unanswered(&self, mut ready: Vec<Stamp>) -> Vec<Stamp> {
        if !ready.is_empty() {
            let log = logged(&self.history.with_file_name("watch.tsv"));
            ready.retain(|stamp| !log.decided(stamp));
        }
        ready
    }
}

// WHY: at the first look all of it was there before, and later only what has not changed since
fn held_before(modified: u64, began: Option<u64>) -> bool {
    began.is_none_or(|began| modified < began)
}

#[cfg(test)]
mod tests {
    use super::held_before;

    #[test]
    fn only_what_is_older_than_the_first_look_counts_as_held_before_it() {
        assert!(held_before(9, None), "the first look");
        assert!(held_before(8, Some(9)));
        assert!(!held_before(9, Some(9)) && !held_before(10, Some(9)));
    }
}
