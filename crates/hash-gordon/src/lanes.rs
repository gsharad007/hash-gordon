use std::sync::Arc;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::thread::{self, Scope, ScopedJoinHandle};

use hash_gordon_core::{Fingerprint, Hasher};

// WHY: a few pieces of slack, so that reading never runs far ahead of the slowest share
const AHEAD: usize = 4;

type Piece = Arc<[u8]>;
type Share<'s> = (SyncSender<Piece>, ScopedJoinHandle<'s, Fingerprint>);

pub(crate) fn hashed<T>(drive: impl FnOnce(&mut dyn FnMut(&[u8])) -> T) -> (T, Fingerprint) {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    match split_over(cores) {
        Some(parts) => shared(parts, drive),
        None => inline(drive),
    }
}

fn split_over(cores: usize) -> Option<usize> {
    (cores > 1).then_some(cores)
}

// WHY: with one core a second thread only adds a copy of every piece
fn inline<T>(drive: impl FnOnce(&mut dyn FnMut(&[u8])) -> T) -> (T, Fingerprint) {
    let mut hasher = Hasher::default();
    let done = drive(&mut |piece| hasher.update(piece));
    (done, hasher.finish())
}

fn shared<T>(parts: usize, drive: impl FnOnce(&mut dyn FnMut(&[u8])) -> T) -> (T, Fingerprint) {
    thread::scope(|scope| {
        let shares = Hasher::default().split(parts).into_iter();
        let (senders, workers): (Vec<_>, Vec<_>) = shares.map(|one| started(scope, one)).unzip();
        let done = drive(&mut |piece| sent(&senders, piece));
        drop(senders);
        (done, Fingerprint::join(workers.into_iter().map(finished)))
    })
}

fn started<'s>(scope: &'s Scope<'s, '_>, mut share: Hasher) -> Share<'s> {
    let (sender, pieces) = sync_channel::<Piece>(AHEAD);
    let worker = scope.spawn(move || {
        for piece in &pieces {
            share.update(&piece);
        }
        share.finish()
    });
    (sender, worker)
}

fn sent(shares: &[SyncSender<Piece>], piece: &[u8]) {
    let piece = Piece::from(piece);
    for share in shares {
        // WHY: a share that stopped has panicked, and joining it passes that on
        share.send(Arc::clone(&piece)).unwrap_or_default();
    }
}

fn finished(worker: ScopedJoinHandle<'_, Fingerprint>) -> Fingerprint {
    worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

#[cfg(test)]
mod tests {
    use hash_gordon_core::Hasher;

    use super::{inline, shared, split_over};

    #[test]
    fn only_more_than_one_core_is_split_over() {
        assert_eq!([1, 2, 8].map(split_over), [None, Some(2), Some(8)]);
    }

    #[test]
    fn any_number_of_shares_gives_the_same_fingerprint() {
        let mut whole = Hasher::default();
        whole.update(b"onetwo");
        let whole = whole.finish();
        assert_eq!(inline(|feed| feed(b"onetwo")).1, whole, "one core");
        for parts in [1, 2, 4, 9, 64] {
            let (said, file) = shared(parts, |feed| {
                feed(b"one");
                feed(b"two");
                parts
            });
            assert_eq!((said, file), (parts, whole.clone()));
        }
    }
}
