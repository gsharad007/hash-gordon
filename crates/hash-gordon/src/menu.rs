use std::path::Path;

use hash_gordon_core::Platform;

use crate::places::platform;
use crate::{Change, Error, Outside, Report};

mod explorer;
mod linux;

const ADD: &str = "Add folder to watched list";

pub(crate) fn changed(change: Change, outside: &Outside<'_>) -> Result<Report, Error> {
    let text = match platform() {
        Platform::Windows => explorer::changed((Path::new("reg"), outside.program), change)?,
        Platform::Linux => linux::changed((outside.env, outside.program), change)?,
    };
    Ok(Report { code: 0, text })
}

#[cfg(test)]
#[cfg(not(miri))]
mod tests;
