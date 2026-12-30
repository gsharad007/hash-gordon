use std::path::Path;
use std::process::{Command, Stdio};

use hash_gordon_core::Mark;

use crate::waits::{self, QUICK};

// WHY: file managers that read emblems show them on the download itself
pub(crate) fn set(program: &Path, file: &Path, mark: Mark) {
    if cfg!(unix) {
        let mut command = gio(program, file, mark);
        command.stdout(Stdio::null()).stderr(Stdio::null());
        // WHY: without gio there is no emblem to show, and the record still says it
        drop(waits::status(&mut command, QUICK));
    }
}

fn gio(program: &Path, file: &Path, mark: Mark) -> Command {
    let mut command = Command::new(program);
    let kind = if mark.emblem().is_some() { "stringv" } else { "unset" };
    command.args(["set", "-t", kind]).arg(file).arg("metadata::emblems").args(mark.emblem());
    command
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use hash_gordon_core::Mark;

    use super::gio;

    fn said(mark: Mark) -> String {
        let command = gio(Path::new("gio"), Path::new("f"), mark);
        let args: Vec<_> = command.get_args().map(|arg| arg.to_string_lossy()).collect();
        args.join(" ")
    }

    #[test]
    fn an_emblem_is_set_or_taken_off() {
        assert_eq!(said(Mark::Failed), "set -t stringv f metadata::emblems emblem-important");
        assert_eq!(said(Mark::Unverified), "set -t unset f metadata::emblems");
    }
}
