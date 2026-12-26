use cucumber::then;

use super::{DAMAGED, Desk};

#[then("the accepted change is logged")]
fn logged(desk: &mut Desk) {
    let log = desk.log.take().unwrap_or_default();
    assert!(log.contains("\taccepted\t") && log.ends_with("\tapp.bin\n"), "{log}");
}

#[then("there is no history")]
fn no_history(desk: &mut Desk) {
    assert_eq!(desk.history.take(), None, "nothing remembered");
}

#[then("the damaged history is left as it was")]
fn still_damaged(desk: &mut Desk) {
    assert_eq!(desk.history.take().as_deref(), Some(DAMAGED), "untouched");
}
