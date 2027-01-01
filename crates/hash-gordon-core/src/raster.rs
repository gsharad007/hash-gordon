use crate::shape::Layer;

// WHY: each pixel is the average of 4 by 4 points, which smooths the edges
const SAMPLES: i64 = 4;

#[derive(Clone, Copy)]
struct Point {
    x: i64,
    y: i64,
}

fn scaled((x, y): (u16, u16), side: i64) -> Point {
    let by = side.saturating_mul(2 * SAMPLES);
    Point { x: i64::from(x).saturating_mul(by), y: i64::from(y).saturating_mul(by) }
}

const fn sampled(pixel: i64, sample: i64) -> i64 {
    let half_steps = pixel.saturating_mul(SAMPLES).saturating_add(sample).saturating_mul(2);
    half_steps.saturating_add(1).saturating_mul(320)
}

fn downward(mut ends: [Point; 2]) -> [Point; 2] {
    ends.sort_by_key(|end| end.y);
    ends
}

// WHY: whether a ray going right from the point crosses the edge, taken from its top end down
fn crosses(at: Point, from: Point, to: Point) -> bool {
    let [high, low] = downward([from, to]);
    if (high.y > at.y) == (low.y > at.y) {
        return false;
    }
    let (rise, run) = (low.y.saturating_sub(high.y), low.x.saturating_sub(high.x));
    let left = at.x.saturating_sub(high.x).saturating_mul(rise);
    left < at.y.saturating_sub(high.y).saturating_mul(run)
}

fn inside(layer: &Layer, at: Point, side: i64) -> bool {
    let corners = layer.corners.iter().map(|corner| scaled(*corner, side));
    let next = corners.clone().cycle().skip(1);
    corners.zip(next).filter(|(from, to)| crosses(at, *from, *to)).count() % 2 == 1
}

fn top(layers: &[Layer], at: Point, side: i64) -> Option<[u8; 3]> {
    layers.iter().rev().find(|layer| inside(layer, at, side)).map(|layer| layer.colour)
}

fn added(sum: [u32; 4], [red, green, blue]: [u8; 3]) -> [u32; 4] {
    let [reds, greens, blues, hits] = sum;
    let plus = |total: u32, one: u8| total.saturating_add(u32::from(one));
    [plus(reds, red), plus(greens, green), plus(blues, blue), hits.saturating_add(1)]
}

fn averaged([red, green, blue, hits]: [u32; 4]) -> [u8; 4] {
    let byte = |value: u32| u8::try_from(value).unwrap_or(u8::MAX);
    let mean = |total: u32| byte(total.checked_div(hits).unwrap_or_default());
    let alpha = byte(hits.saturating_mul(255).saturating_add(8) / 16);
    [mean(red), mean(green), mean(blue), alpha]
}

fn pixel(layers: &[Layer], (x, y): (i64, i64), side: i64) -> [u8; 4] {
    let points = (0..SAMPLES).flat_map(|down| {
        (0..SAMPLES).map(move |across| Point { x: sampled(x, across), y: sampled(y, down) })
    });
    averaged(points.filter_map(|at| top(layers, at, side)).fold([0; 4], added))
}

// WHY: red, green, blue, alpha, from the top row down
pub(crate) fn pixels(layers: &[Layer], side: u8) -> Vec<[u8; 4]> {
    let side = i64::from(side);
    let row = |y| (0..side).map(move |x| pixel(layers, (x, y), side));
    (0..side).flat_map(row).collect()
}
