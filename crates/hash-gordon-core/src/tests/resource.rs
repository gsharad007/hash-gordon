use crate::{Status, app_ico, app_res};

fn four(bytes: &[u8], at: usize) -> usize {
    let mut word = [0; 4];
    word.copy_from_slice(&bytes[at..at + 4]);
    usize::try_from(u32::from_le_bytes(word)).expect("fits")
}

// WHY: data size, header size, then the type and the name as numbers, each after 0xffff
fn resources(res: &[u8]) -> Vec<(usize, usize, Vec<u8>)> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < res.len() {
        let (size, head) = (four(res, at), four(res, at + 4));
        let number = |from: usize| usize::from(res[at + from + 2]);
        found.push((number(8), number(12), res[at + head..at + head + size].to_vec()));
        at += head + size.div_ceil(4) * 4;
    }
    found
}

#[test]
// WHY: drawing is millions of steps to an interpreter, and holds nothing unsafe
#[cfg_attr(miri, ignore)]
fn a_program_carries_the_app_icon_at_every_size() {
    let found = resources(&app_res());
    let kinds: Vec<(usize, usize)> = found.iter().map(|(kind, name, _)| (*kind, *name)).collect();
    assert_eq!(kinds, [(0, 0), (3, 1), (3, 2), (3, 3), (14, 1)]);
    let ico = app_ico(Status::Idle);
    let images: Vec<u8> = found[1..4].iter().flat_map(|(_, _, data)| data.clone()).collect();
    assert_eq!(images, ico[6 + 16 * 3..], "the same bitmaps as the icon file");
    let group = &found[4].2;
    assert_eq!((&group[..6], group.len()), (&[0, 0, 1, 0, 3, 0][..], 6 + 14 * 3));
    for (number, entry) in group[6..].chunks(14).enumerate() {
        assert_eq!(entry[..12], ico[6 + 16 * number..][..12], "as the icon file lists it");
        assert_eq!(usize::from(entry[12]), number + 1);
    }
}
