use crate::icon::APP_SIDES;
use crate::{Status, icofile, look, raster};

const ICON: u16 = 3;
const GROUP: u16 = 14;
const ENGLISH: u16 = 0x0409;
const MOVABLE_PURE: u16 = 0x1010;

#[doc = include_str!("../docs/api/app_res.md")]
#[must_use]
pub fn app_res() -> Vec<u8> {
    let images = drawn();
    // WHY: a resource file opens with an empty entry, which tells it from the older 16 bit kind
    let empty = entry((0, 0), (0, 0), &[]);
    let icons = (1..).zip(&images).flat_map(|(number, (_, data))| held((ICON, number), data));
    empty.into_iter().chain(icons).chain(held((GROUP, 1), &group(&images))).collect()
}

fn drawn() -> [(u8, Vec<u8>); 3] {
    let layers = look::layers(Status::Idle);
    APP_SIDES.map(|side| (side, icofile::bitmap(side, &raster::pixels(&layers, side))))
}

fn held(named: (u16, u16), data: &[u8]) -> Vec<u8> {
    entry(named, (ENGLISH, MOVABLE_PURE), data)
}

fn group(images: &[(u8, Vec<u8>)]) -> Vec<u8> {
    let count = u8::try_from(images.len()).unwrap_or(u8::MAX);
    let listed = (1..).zip(images).flat_map(|(number, image)| listed(number, image));
    [0, 0, 1, 0, count, 0].into_iter().chain(listed).collect()
}

// WHY: as an icon file lists an image, with the resource's number in place of where it starts
fn listed(number: u16, (side, bitmap): &(u8, Vec<u8>)) -> impl Iterator<Item = u8> {
    let head = [*side, *side, 0, 0, 1, 0, 32, 0];
    head.into_iter().chain(four(bitmap.len())).chain(number.to_le_bytes())
}

// WHY: sizes, type and name as numbers, then version, flags and language, padded to four bytes
fn entry(named: (u16, u16), tagged: (u16, u16), data: &[u8]) -> Vec<u8> {
    let head = [four(data.len()), four(32)].concat();
    let mut entry = [head, header(named, tagged), data.to_vec()].concat();
    entry.resize(entry.len().next_multiple_of(4), 0);
    entry
}

fn header((kind, name): (u16, u16), (language, flags): (u16, u16)) -> Vec<u8> {
    let numbered = [0xffff, kind, 0xffff, name].into_iter().flat_map(u16::to_le_bytes);
    let tags = [flags, language].into_iter().flat_map(u16::to_le_bytes);
    numbered.chain([0; 4]).chain(tags).chain([0; 8]).collect()
}

fn four(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes()
}
