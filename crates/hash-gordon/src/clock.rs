use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub(crate) fn seconds() -> u64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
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
    #[cfg_attr(miri, ignore)]
    fn a_pause_lasts_and_says_to_go_on() {
        let before = Instant::now();
        assert!(super::pause(Duration::from_millis(20)), "go on");
        assert!(before.elapsed() >= Duration::from_millis(20), "waited");
    }
}
