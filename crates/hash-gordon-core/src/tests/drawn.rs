use crate::{Algorithm, Fingerprint, Hasher, Mark, ico, mime_name, svg};

fn print(bytes: &[u8]) -> Fingerprint {
    let mut hasher = Hasher::default();
    hasher.update(bytes);
    hasher.finish()
}

// WHY: the pictures were looked at once; these pin every pixel of them
#[test]
fn every_icon_is_drawn_as_it_was() {
    let pinned = [
        (Mark::Verified, "abb4b39d66f13c9abd17b5a3ff883b64452b62175fd1ab80fb23ab3144f7f260"),
        (Mark::Matched, "e301160786c240f8a309937a337cae32bf8f78dbc52f36feb469e55a3ef93e17"),
        (Mark::Unverified, "5f9486ae6feeed5e5768c10f3f2ac2aac28585e4bbf0f80f24bedb8ab83827c2"),
        (Mark::Failed, "345c67d1fd247cac81dd7de00d0bcad59dfa31a1a4589f8c160b4782007f177a"),
    ];
    for (mark, pin) in pinned {
        assert_eq!(print(&ico(mark)).hex(Algorithm::Sha256), pin, "{mark:?}");
    }
}

#[test]
fn each_mark_has_its_own_picture_and_type_name() {
    let paths = ["M8 16l6 6 10-10", "M9 16h5M18 16h5", "M9 16h14", "M9 9l14 14M23 9L9 23"];
    for (mark, path) in Mark::ALL.into_iter().zip(paths) {
        assert!(svg(mark).contains(&format!("d=\"{path}\"")), "{}", svg(mark));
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
