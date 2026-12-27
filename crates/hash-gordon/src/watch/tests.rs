use super::alone;

#[test]
fn the_lock_is_given_up_even_while_a_copy_of_the_file_is_open() {
    let folder = tempfile::tempdir().expect("a folder");
    let place = folder.path().join("watch.lock");
    let held = alone(&place).expect("alone");
    let copy = held.0.try_clone().expect("copied");
    drop(held);
    assert!(alone(&place).is_ok(), "released");
    drop(copy);
}
