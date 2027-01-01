use crate::Status;
use crate::shape::{BAR, CROSS, Corners, DOTS, EQUALS, FACE, HASH, Layer, PAUSE, SHIELD, TICK};

const WHITE: [u8; 3] = [255, 255, 255];

type Look = ([u8; 3], [u8; 3], &'static [Corners]);

// WHY: face, rim and sign
const fn answered(status: Status) -> Look {
    match status {
        Status::Verified => ([21, 128, 61], [134, 239, 172], &TICK),
        Status::Matched => ([29, 78, 216], [147, 197, 253], &EQUALS),
        Status::Unverified => ([100, 116, 139], [203, 213, 225], &BAR),
        Status::Failed => ([190, 18, 60], [253, 164, 175], &CROSS),
        other => unanswered(other),
    }
}

const fn unanswered(status: Status) -> Look {
    match status {
        Status::Verifying => ([124, 58, 237], [196, 181, 253], &DOTS),
        Status::Paused => ([156, 163, 175], [229, 231, 235], &PAUSE),
        _ => ([69, 39, 160], [91, 124, 250], &HASH),
    }
}

pub(crate) fn layers(status: Status) -> Vec<Layer> {
    let (face, rim, sign) = answered(status);
    let shield = [Layer { corners: SHIELD, colour: rim }, Layer { corners: FACE, colour: face }];
    let signed = sign.iter().map(|corners| Layer { corners, colour: WHITE });
    shield.into_iter().chain(signed).collect()
}
