use std::collections::BTreeSet;
use std::path::PathBuf;

use hash_gordon_core::Stamp;

use super::Watch;
use super::folder;
use super::tell;
use crate::{Error, Report};

pub(super) struct Batch {
    left: Vec<Stamp>,
    paths: BTreeSet<String>,
    passed: Vec<String>,
}

#[derive(Default)]
pub(super) struct Queue {
    pub(super) batches: Vec<Batch>,
    pub(super) looked: Option<u64>,
    pub(super) busy: bool,
    pub(super) known: BTreeSet<PathBuf>,
    pub(super) began: Option<u64>,
    pub(super) depth: u64,
}

impl Batch {
    // WHY: the newest is taken first, being the one somebody is waiting for
    pub(super) fn new(mut left: Vec<Stamp>) -> Option<Self> {
        left.sort_by_key(|stamp| stamp.modified);
        let paths = left.iter().map(|stamp| stamp.path.clone()).collect();
        (!left.is_empty()).then(|| Self { left, paths, passed: Vec::new() })
    }
}

impl Watch<'_> {
    // WHY: one file a turn, so that clicks and new downloads are seen between them
    pub(super) fn next(&mut self, report: &mut Report) -> Result<(), Error> {
        let Some(mut batch) = self.queue.batches.pop() else { return Ok(()) };
        let there = batch.left.pop().filter(folder::unchanged);
        if let Some(stamp) = there {
            batch.passed.extend(self.settled((stamp, &batch.paths), report)?);
        }
        self.kept(batch);
        Ok(())
    }

    fn kept(&mut self, batch: Batch) {
        if !batch.left.is_empty() {
            self.queue.batches.push(batch);
        } else if self.settings.then.passes {
            tell::passes(&batch.passed, self.outside.alert);
        }
    }
}
