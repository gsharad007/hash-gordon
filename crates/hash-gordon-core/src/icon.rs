use crate::Mark;

const SIDE: i32 = 32;

#[derive(Clone, Copy)]
struct Look {
    colour: [u8; 3],
    sign: Sign,
}

#[derive(Clone, Copy)]
enum Sign {
    Tick,
    TwoDots,
    Bar,
    Cross,
}

const fn look(mark: Mark) -> Look {
    let (colour, sign) = match mark {
        Mark::Verified => ([30, 130, 60], Sign::Tick),
        Mark::Matched => ([30, 90, 160], Sign::TwoDots),
        Mark::Unverified => ([120, 120, 120], Sign::Bar),
        Mark::Failed => ([190, 30, 30], Sign::Cross),
    };
    Look { colour, sign }
}

fn signed(sign: Sign, x: i32, y: i32) -> bool {
    match sign {
        Sign::Tick => {
            (8..=24).contains(&x) && near(y, x.saturating_add(8).min(36_i32.saturating_sub(x)))
        }
        Sign::TwoDots => middle(y) && ((9..=13).contains(&x) || (18..=22).contains(&x)),
        Sign::Bar => middle(y) && (9..=22).contains(&x),
        Sign::Cross => crossed(x, y),
    }
}

fn middle(y: i32) -> bool {
    (14..=17).contains(&y)
}

fn crossed(x: i32, y: i32) -> bool {
    (9..=22).contains(&x) && (near(y, x) || near(y, 31_i32.saturating_sub(x)))
}

const fn near(one: i32, other: i32) -> bool {
    one.abs_diff(other) <= 1
}

// WHY: blue, green, red, alpha is how an icon file holds a pixel
fn pixel(look: Look, x: i32, y: i32) -> [u8; 4] {
    let from_middle = |at: i32| at.saturating_mul(2).saturating_add(1).saturating_sub(SIDE);
    let (across, down) = (from_middle(x), from_middle(y));
    let [red, green, blue] = look.colour;
    let face = if signed(look.sign, x, y) { [255; 4] } else { [blue, green, red, 255] };
    let reach = across.saturating_pow(2).saturating_add(down.saturating_pow(2));
    if reach <= SIDE.saturating_pow(2) { face } else { [0; 4] }
}

// WHY: one image of 32 by 32, then its size and place in the file
const DIRECTORY: [u8; 22] =
    [0, 0, 1, 0, 1, 0, 32, 32, 0, 0, 1, 0, 32, 0, 168, 16, 0, 0, 22, 0, 0, 0];
// WHY: a bitmap header, with twice the height for the unused mask and 32 bits a pixel
const BITMAP: [u8; 40] = [
    40, 0, 0, 0, 32, 0, 0, 0, 64, 0, 0, 0, 1, 0, 32, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

#[doc = include_str!("../docs/api/ico.md")]
#[must_use]
pub fn ico(mark: Mark) -> Vec<u8> {
    let look = look(mark);
    let rows = (0..SIDE).rev().flat_map(|y| (0..SIDE).flat_map(move |x| pixel(look, x, y)));
    let unused = [0; 128];
    DIRECTORY.into_iter().chain(BITMAP).chain(rows).chain(unused).collect()
}

#[doc = include_str!("../docs/api/svg.md")]
#[must_use]
pub fn svg(mark: Mark) -> String {
    let [red, green, blue] = look(mark).colour;
    let disc = format!("<circle cx=\"16\" cy=\"16\" r=\"16\" fill=\"rgb({red},{green},{blue})\"/>");
    let head = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\">";
    let path = path(look(mark).sign);
    let drawn = format!("<path d=\"{path}\" stroke=\"#fff\" stroke-width=\"3\" fill=\"none\"/>");
    [head, &disc, &drawn, "</svg>\n"].concat()
}

const fn path(sign: Sign) -> &'static str {
    match sign {
        Sign::Tick => "M8 16l6 6 10-10",
        Sign::TwoDots => "M9 16h5M18 16h5",
        Sign::Bar => "M9 16h14",
        Sign::Cross => "M9 9l14 14M23 9L9 23",
    }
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
