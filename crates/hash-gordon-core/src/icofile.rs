// WHY: a directory of sizes, then for each a header, BGRA rows from the bottom up and an empty mask
pub(crate) fn file(images: &[(u8, Vec<[u8; 4]>)]) -> Vec<u8> {
    let count = u8::try_from(images.len()).unwrap_or(u8::MAX);
    let start = usize::from(count).saturating_mul(16).saturating_add(6);
    let (entries, bitmaps) = laid(images, start);
    [0, 0, 1, 0, count, 0].into_iter().chain(entries).chain(bitmaps).collect()
}

// WHY: each entry says where its bitmap starts, after all the entries and the bitmaps before it
fn laid(images: &[(u8, Vec<[u8; 4]>)], start: usize) -> (Vec<u8>, Vec<u8>) {
    let (mut entries, mut bitmaps) = (Vec::new(), Vec::new());
    for (side, pixels) in images {
        let bitmap = bitmap(*side, pixels);
        entries.extend(entry(*side, bitmap.len(), start.saturating_add(bitmaps.len())));
        bitmaps.extend(bitmap);
    }
    (entries, bitmaps)
}

fn four(value: usize) -> [u8; 4] {
    u32::try_from(value).unwrap_or(u32::MAX).to_le_bytes()
}

fn entry(side: u8, length: usize, at: usize) -> impl Iterator<Item = u8> {
    let head = [side, side, 0, 0, 1, 0, 32, 0];
    head.into_iter().chain(four(length)).chain(four(at))
}

fn header(side: u8) -> impl Iterator<Item = u8> {
    let tall = usize::from(side).saturating_mul(2);
    let sizes = [four(40), four(usize::from(side)), four(tall), [1, 0, 32, 0]];
    sizes.into_iter().flatten().chain([0; 24])
}

fn mask(side: u8) -> usize {
    usize::from(side).div_ceil(32).saturating_mul(4).saturating_mul(usize::from(side))
}

pub(crate) fn bitmap(side: u8, pixels: &[[u8; 4]]) -> Vec<u8> {
    let rows = pixels.chunks(usize::from(side.max(1))).rev().flatten();
    let bytes = rows.flat_map(|[red, green, blue, alpha]| [*blue, *green, *red, *alpha]);
    let empty = std::iter::repeat_n(0, mask(side));
    header(side).chain(bytes).chain(empty).collect()
}
