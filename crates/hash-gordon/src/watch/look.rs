use std::path::PathBuf;

use hash_gordon_core::{Moment, Stamp};

use super::{SCAN_ASKED, Watch, folder, queue};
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
        let found = self.walked(&self.roots);
        self.tracker.skip(&found);
        self.queue.batches = queue::Batch::new(found).into_iter().collect();
    }

    fn rooted(&self) -> Vec<PathBuf> {
        places(&self.settings, self.outside.env).into_iter().map(|(_, folder)| folder).collect()
    }

    fn walked(&self, roots: &[PathBuf]) -> Vec<Stamp> {
        folder::all(roots.iter().map(PathBuf::as_path), self.settings.depth)
    }

    // WHY: what a folder already holds was not just downloaded; only a single look takes it all
    fn noted(&mut self) {
        let new = self.roots.iter().filter(|root| !self.queue.known.contains(*root));
        let new: Vec<PathBuf> = new.cloned().collect();
        if !self.wanted.once && !new.is_empty() {
            let found = self.walked(&new);
            self.tracker.skip(&found);
        }
        self.queue.known.extend(new);
    }

    fn ready(&mut self) -> Vec<Stamp> {
        self.roots = self.rooted();
        self.noted();
        let found = self.walked(&self.roots);
        let moment = Moment { now: self.running.seconds(), settle: self.settings.settle };
        self.tracker.observe(moment, found)
    }
}
