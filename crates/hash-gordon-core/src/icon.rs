use crate::shape::Layer;
use crate::{Mark, Status, icofile, look, raster};

pub(crate) const APP_SIDES: [u8; 3] = [16, 32, 48];

#[doc = include_str!("../docs/api/ico.md")]
#[must_use]
pub fn ico(mark: Mark) -> Vec<u8> {
    icofile::file(&[(32, raster::pixels(&look::layers(mark.into()), 32))])
}

#[doc = include_str!("../docs/api/app_ico.md")]
#[must_use]
pub fn app_ico(status: Status) -> Vec<u8> {
    let layers = look::layers(status);
    icofile::file(&APP_SIDES.map(|side| (side, raster::pixels(&layers, side))))
}

#[doc = include_str!("../docs/api/app_pixels.md")]
#[must_use]
pub fn app_pixels(side: u8, status: Status) -> Vec<[u8; 4]> {
    raster::pixels(&look::layers(status), side)
}

#[doc = include_str!("../docs/api/svg.md")]
#[must_use]
pub fn svg(mark: Mark) -> String {
    scalable(&look::layers(mark.into()))
}

#[doc = include_str!("../docs/api/app_svg.md")]
#[must_use]
pub fn app_svg(status: Status) -> String {
    scalable(&look::layers(status))
}

fn scalable(layers: &[Layer]) -> String {
    let head = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 320\">\n";
    let paths: String = layers.iter().map(path).collect();
    [head, &paths, "</svg>\n"].concat()
}

fn path(layer: &Layer) -> String {
    let [red, green, blue] = layer.colour;
    let points: Vec<String> = layer.corners.iter().map(|(x, y)| format!("{x} {y}")).collect();
    let (fill, line) = (format!("#{red:02x}{green:02x}{blue:02x}"), points.join(" "));
    format!("    <path fill=\"{fill}\" d=\"M{line}Z\" />\n")
}

#[doc = include_str!("../docs/api/mime_name.md")]
#[must_use]
pub fn mime_name(mark: Mark) -> String {
    ["application-x-hash-gordon-", mark.key()].concat()
}

#[doc = include_str!("../docs/api/mime_package.md")]
#[must_use]
pub fn mime_package() -> String {
    let types: String = Mark::ALL.into_iter().map(mime_type).collect();
    let head = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";
    let open = "<mime-info xmlns=\"http://www.freedesktop.org/standards/shared-mime-info\">\n";
    [head, open, &types, "</mime-info>\n"].concat()
}

fn mime_type(mark: Mark) -> String {
    let (key, icon) = (mark.key(), mime_name(mark));
    let name = format!("application/x-hash-gordon-{key}");
    let said = format!("<comment>Hash Gordon: {key}</comment><icon name=\"{icon}\"/>");
    let kin = "<sub-class-of type=\"text/plain\"/>";
    format!("<mime-type type=\"{name}\">{said}{kin}<glob pattern=\"*.hg-{key}\"/></mime-type>\n")
}
