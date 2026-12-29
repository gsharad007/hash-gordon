#[cfg(unix)]
use std::ffi::OsStr;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

const MARK: &str = "hex:";

// WHY: a log line holds text without tabs or ends of lines, and the name must still open the file
pub(super) fn written(path: &Path) -> String {
    let plain = |text: &&str| !text.starts_with(MARK) && !text.chars().any(char::is_control);
    path.to_str().filter(plain).map_or_else(|| marked(path), str::to_owned)
}

pub(super) fn real(written: &str) -> PathBuf {
    let bytes = written.strip_prefix(MARK).and_then(unhex);
    bytes.map_or_else(|| PathBuf::from(written), |bytes| PathBuf::from(native(&bytes)))
}

pub(super) fn shown(written: &str) -> String {
    real(written).to_string_lossy().replace(char::is_control, "?")
}

fn marked(path: &Path) -> String {
    let bytes = path.as_os_str().as_encoded_bytes();
    let hex = bytes.iter().map(|byte| format!("{byte:02x}"));
    std::iter::once(MARK.to_owned()).chain(hex).collect()
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    let pair = |pair: &[u8]| {
        let text = std::str::from_utf8(pair).ok().filter(|text| text.len() == 2)?;
        u8::from_str_radix(text, 16).ok()
    };
    text.as_bytes().chunks(2).map(pair).collect()
}

// WHY: a name that is not UTF-16 cannot be rebuilt without unsafe code, so there it is opened as read
fn native(bytes: &[u8]) -> OsString {
    #[cfg(unix)]
    let name = <OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes).to_owned();
    #[cfg(not(unix))]
    let name = String::from_utf8_lossy(bytes).into_owned().into();
    name
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{real, shown, written};

    #[test]
    fn a_plain_name_is_written_as_it_is_and_any_other_comes_back_whole() {
        assert_eq!(written(Path::new("/d/app")), "/d/app");
        for odd in ["/d/a\tb", "hex:41"] {
            assert!(written(Path::new(odd)).starts_with("hex:"), "{odd}");
            assert_eq!(real(&written(Path::new(odd))), Path::new(odd));
        }
        assert_eq!(shown(&written(Path::new("/d/a\nb"))), "/d/a?b");
        assert_eq!(real("hex:zz"), Path::new("hex:zz"), "not ours to decode");
        assert_eq!(real("hex:4"), Path::new("hex:4"), "half a byte");
    }
}
