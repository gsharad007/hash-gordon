use std::collections::BTreeSet;

use crate::{
    Algorithm, Fingerprint, Hasher, Mark, Status, app_ico, app_pixels, app_svg, ico, mime_name, svg,
};

fn print(bytes: &[u8]) -> Fingerprint {
    let mut hasher = Hasher::default();
    hasher.update(bytes);
    hasher.finish()
}

// WHY: the pictures were looked at once; these pin every pixel of them
#[test]
// WHY: drawing is millions of steps to an interpreter, and holds nothing unsafe
#[cfg_attr(miri, ignore)]
fn every_icon_is_drawn_as_it_was() {
    let pinned = [
        (Mark::Verified, "cd387fa76eca067b10261cf13f8ce987a6ed72a5f3ec45019816c2f73ab2f27a"),
        (Mark::Matched, "b1d7067982d5bd6750de81af06f43e6bc1bf93521ac7ae31a5f738c32f7ef51d"),
        (Mark::Unverified, "84eb6cb16bd628245af88da46ee379470b311dd7060bff687e5d63e667499fa6"),
        (Mark::Failed, "7ca0ddda71c34049e49a42983f4e20dd3a4d7e2b9d70664dc9e3fb24e0af63b4"),
    ];
    for (mark, pin) in pinned {
        assert_eq!(print(&ico(mark)).hex(Algorithm::Sha256), pin, "{mark:?}");
    }
}

// WHY: at 8 pixels some points lie level with a corner, which has to count once
#[test]
#[cfg_attr(miri, ignore)]
fn corners_level_with_a_point_are_counted_once() {
    let drawn: Vec<u8> = Status::ALL.map(|one| app_pixels(8, one)).concat().concat();
    assert_eq!(
        print(&drawn).hex(Algorithm::Sha256),
        "0386cdc445696b2df7194cd1a511a31282aac9c49735e5c6b5da83ac56bc60d9"
    );
}

#[test]
fn each_mark_has_its_own_picture_and_type_name() {
    for mark in Mark::ALL {
        assert!(svg(mark).starts_with("<svg "), "{}", svg(mark));
        assert_eq!(mime_name(mark), format!("application-x-hash-gordon-{}", mark.key()));
    }
}

#[test]
fn shares_are_made_to_take_about_as_long_as_each_other() {
    let shares = Hasher::default().split(2);
    let held = shares.into_iter().map(|share| {
        let file = share.finish();
        Algorithm::ALL.into_iter().filter(|one| !file.hex(*one).is_empty()).collect::<Vec<_>>()
    });
    let held: Vec<_> = held.collect();
    let slow = vec![Algorithm::Sha384, Algorithm::Sha3x512, Algorithm::Blake2b];
    let rest = [Algorithm::Sha256, Algorithm::Sha512, Algorithm::Sha3x256, Algorithm::Blake3];
    assert_eq!(held, [slow, [&rest[..], &[Algorithm::Sha1, Algorithm::Md5]].concat()]);
}

#[test]
// WHY: drawing is millions of steps to an interpreter, and holds nothing unsafe
#[cfg_attr(miri, ignore)]
fn the_app_icon_is_the_shield_in_the_extension_and_the_windows_file() {
    let extension = [
        (Status::Idle, include_str!("../../../../extension/icon.svg")),
        (Status::Verifying, include_str!("../../../../extension/status-verifying.svg")),
        (Status::Verified, include_str!("../../../../extension/status-verified.svg")),
        (Status::Matched, include_str!("../../../../extension/status-matched.svg")),
        (Status::Unverified, include_str!("../../../../extension/status-unverified.svg")),
        (Status::Failed, include_str!("../../../../extension/status-failed.svg")),
    ];
    for (status, file) in extension {
        assert_eq!(app_svg(status), file, "{status:?}");
    }
    assert_eq!(app_ico(Status::Idle), include_bytes!("../../../../assets/hash-gordon.ico"));
}

#[test]
// WHY: drawing is millions of steps to an interpreter, and holds nothing unsafe
#[cfg_attr(miri, ignore)]
fn the_app_icon_has_a_rimmed_shield_with_a_white_hash() {
    let drawn = app_pixels(32, Status::Idle);
    let at = |x: usize, y: usize| drawn.get(y * 32 + x).copied();
    assert_eq!(drawn.len(), 32 * 32);
    assert_eq!(at(0, 0), Some([0, 0, 0, 0]), "outside");
    assert_eq!(at(16, 5), Some([69, 39, 160, 255]), "face");
    assert_eq!(at(16, 12), Some([255, 255, 255, 255]), "bar of the hash");
    assert_eq!(at(3, 10), Some([91, 124, 250, 255]), "rim");
    let every: BTreeSet<Vec<[u8; 4]>> =
        Status::ALL.map(|one| app_pixels(16, one)).into_iter().collect();
    assert_eq!(every.len(), Status::ALL.len(), "each status looks its own way");
}
