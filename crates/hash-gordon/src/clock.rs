use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(crate) fn seconds() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

// WHY: how long a file has been still must not move when the wall clock is set
pub(crate) struct Stopwatch(Instant);

impl Stopwatch {
    pub(crate) fn start() -> Self {
        Self(Instant::now())
    }

    pub(crate) fn seconds(&self) -> u64 {
        self.0.elapsed().as_secs()
    }
}

pub(crate) struct Deadline(Instant);

impl Deadline {
    pub(crate) fn after(limit: Duration) -> Self {
        let now = Instant::now();
        // WHY: a limit too far off to hold has no end that matters, so it is taken as due now
        Self(now.checked_add(limit).unwrap_or(now))
    }

    pub(crate) fn passed(&self) -> bool {
        Instant::now() >= self.0
    }
}

#[doc = include_str!("../docs/api/pause.md")]
#[must_use]
pub(crate) fn pause(how_long: Duration) -> bool {
    thread::sleep(how_long);
    true
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    #[test]
    fn a_stopwatch_counts_the_seconds_since_it_started() {
        let started = Instant::now().checked_sub(Duration::from_secs(5)).expect("up that long");
        assert_eq!(super::Stopwatch(started).seconds(), 5);
    }

    #[test]
    fn a_deadline_passes_when_its_time_is_up_and_not_before() {
        assert!(super::Deadline::after(Duration::ZERO).passed());
        assert!(!super::Deadline::after(Duration::from_secs(60)).passed());
    }

    #[test]
    #[cfg_attr(miri, ignore)]
    fn a_pause_lasts_and_says_to_go_on() {
        let before = Instant::now();
        assert!(super::pause(Duration::from_millis(20)), "go on");
        assert!(before.elapsed() >= Duration::from_millis(20), "waited");
    }
}
