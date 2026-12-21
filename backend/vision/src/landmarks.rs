//! Editable top landmarks from the silhouette. Work in a rectified plane while
//! retaining image coordinates for every vertex. No full-image warp is needed.
use crate::geometry::{Plane, Vec2};
use crate::mask::Preview;
use crate::{Lines, Point};

#[derive(Clone, Copy)]
struct Vertex {
    pixel: Point,
    x: f64,
    y: f64,
}

fn vertex(vertices: &[Vertex], score: impl Fn(Vertex) -> f64) -> Vertex {
    let mut best = vertices[0];
    let mut minimum = f64::INFINITY;
    for &v in vertices {
        let value = score(v);
        if value < minimum {
            best = v;
            minimum = value;
        }
    }
    best
}

fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
        (lo.min(v), hi.max(v))
    })
}

/// Use the longest near-horizontal support at the bottom to compensate for
/// camera roll. A nearly vertical or upside-down top needs a new capture.
fn hem_direction(contour: &[Vertex]) -> Point {
    let mut best = (0, [1.0, 0.0]);
    for degrees in -32_i32..=32 {
        let angle = f64::from(degrees).to_radians();
        let direction = [angle.cos(), angle.sin()];
        let depth = |p: &Vertex| p.y * direction[0] - p.x * direction[1];
        let along = |v: &Vertex| v.x * direction[0] + v.y * direction[1];
        let (left, right) = extent(contour.iter().map(along));
        let centre = (left + right) * 0.5;
        // A cropped jacket can have cuffs below the body. Anchor the hem
        // search near the centre and score inliers on *both* sides of the line.
        let (lo, hi) = extent(
            contour
                .iter()
                .filter(|p| (along(p) - centre).abs() < 0.14 * (right - left))
                .map(depth),
        );
        let count = contour
            .iter()
            .filter(|v| (depth(v) - hi).abs() < 0.009 * (hi - lo))
            .count();
        if count > best.0 {
            best = (count, direction);
        }
    }
    best.1
}

/// Follow the connected central hem, excluding low cuffs separated by air.
fn torso_span(points: &[Vertex]) -> Option<(f64, f64, f64)> {
    let (left, right) = extent(points.iter().map(|p| p.x));
    let centre = (left + right) * 0.5;
    let width = right - left;
    let (top, bottom) = extent(
        points
            .iter()
            .filter(|p| (p.x - centre).abs() < 0.14 * width)
            .map(|p| p.y),
    );
    let mut band: Vec<_> = points
        .iter()
        .filter(|p| (bottom - p.y).abs() < 0.035 * (bottom - top))
        .map(|p| p.x)
        .collect();
    band.sort_unstable_by(f64::total_cmp);
    let mut lo = band.iter().position(|&x| x >= centre)?;
    let mut hi = lo;
    let gap = 0.025 * width;
    while lo > 0 && band[lo] - band[lo - 1] < gap {
        lo -= 1;
    }
    while hi + 1 < band.len() && band[hi + 1] - band[hi] < gap {
        hi += 1;
    }
    (band[lo] <= centre && band[hi] > centre).then_some((band[lo], band[hi], bottom))
}

/// Top edge at horizontal position x, normalized to one torso half-width.
fn upper(points: &[Vertex], x: f64) -> Vertex {
    vertex(points, |v| v.y + 2.0 * (v.x - x).abs())
}

fn shoulder(points: &[Vertex], side: f64) -> Vertex {
    // Where the shallow shoulder slope turns into a steeper outer sleeve slope.
    // A soft prior provides an editable starting point on dropped shoulders.
    let mut best = (f64::NEG_INFINITY, upper(points, side * 0.88));
    for i in 0..=20 {
        let x = side * (0.70 + 0.018 * f64::from(i));
        let p = upper(points, x);
        let turn = upper(points, x - 0.14).y + upper(points, x + 0.14).y - 2.0 * p.y;
        let score = turn - 0.055 * (x.abs() - 0.88).abs();
        if score > best.0 {
            best = (score, p);
        }
    }
    best.1
}

fn armpit(points: &[Vertex], side: f64) -> Option<Vertex> {
    // Ignore the top edge and seek the inward bend between sleeve and torso.
    let mut best = None;
    let mut minimum = f64::INFINITY;
    for &p in points {
        let x = p.x * side;
        if !(0.48..=1.38).contains(&x) || !(0.16..=0.68).contains(&p.y) {
            continue;
        }
        let score = x + 0.58 * p.y;
        if score < minimum && p.y > upper(points, p.x).y + 0.055 {
            minimum = score;
            best = Some(p);
        }
    }
    best
}

fn shoulder_high_point(points: &[Vertex]) -> Vertex {
    let mut high = vertex(points, |p| {
        if (0.28..=0.56).contains(&p.x) {
            p.y - 0.055 * p.x
        } else {
            f64::INFINITY
        }
    });
    // A stand collar can rise above the beginning of the shoulder seam. Look
    // for the turn from a steep collar edge to the shallower shoulder slope.
    let mut best = 0.012;
    for i in 0..=12 {
        let x = 0.32 + 0.017 * f64::from(i);
        let p = upper(points, x);
        let inner = upper(points, x - 0.12);
        let outer = upper(points, x + 0.12);
        // A scoop neck rises towards the shoulder. Only a *descending*
        // inner edge followed by a shallow seam can indicate a stand collar.
        if inner.y >= p.y - 0.01 || outer.y < p.y - 0.005 {
            continue;
        }
        let turn = 2.0 * p.y - inner.y - outer.y;
        if turn > best {
            high = p;
            best = turn;
        }
    }
    high
}

pub(crate) fn locate(preview: &Preview, contour: &[Point], plane: Option<Plane>) -> Option<Lines> {
    // A complicated perimeter is more likely to be clutter than a single top.
    if contour.len() < 48 || contour.len() > 8 * (preview.width + preview.height) {
        return None;
    }
    let map = |p| plane.map_or(p, |calibration| calibration.metric(p));
    let centre = preview.original([preview.width as f64 / 2.0, preview.height as f64 / 2.0]);
    let right = map(centre.plus([1.0, 0.0])).minus(map(centre)).unit();
    let down = map(centre.plus([0.0, 1.0])).minus(map(centre));
    let vertical = right.normal().times(right.cross(down).signum());
    let mut points: Vec<_> = contour
        .iter()
        .map(|&local| {
            let pixel = preview.original(local);
            let metric = map(pixel);
            Vertex {
                pixel,
                x: metric.dot(right),
                y: metric.dot(vertical),
            }
        })
        .collect();
    let hem = hem_direction(&points);
    for v in &mut points {
        let xy = [v.x, v.y];
        v.x = xy.dot(hem);
        v.y = xy.dot(hem.normal());
    }
    let (top, _) = extent(points.iter().map(|v| v.y));
    let (left, right, bottom) = torso_span(&points)?;
    let h = bottom - top;
    let middle = (left + right) * 0.5;
    let radius = (right - left) * 0.5;
    if !(0.16..=0.72).contains(&(radius / h)) {
        return None;
    }
    for v in &mut points {
        v.x = (v.x - middle) / radius;
        v.y = (v.y - top) / h;
    }
    let left_cuff = vertex(&points, |p| p.x + 0.08 * p.y);
    let cuff = vertex(&points, |p| -p.x + 0.08 * p.y);
    if left_cuff.x > -1.08 || cuff.x < 1.08 || cuff.y > 1.10 || left_cuff.y > 1.10 {
        return None;
    }
    let left_pit = armpit(&points, -1.0)?;
    let right_pit = armpit(&points, 1.0)?;
    if (left_pit.y - right_pit.y).abs() > 0.13 {
        return None;
    }
    let chest_y = left_pit.y.max(right_pit.y) + 0.015;
    let chest = |pit: Vertex| {
        vertex(&points, |p| {
            (p.x - pit.x).abs() + 8.0 * (p.y - chest_y).abs()
        })
    };
    let chest = [chest(left_pit).pixel, chest(right_pit).pixel];
    // Shoulder position tracks the upper torso. Using the hem as a proxy
    // pushes the search out along the sleeves on flared cuts.
    let torso_centre = 0.5 * (left_pit.x + right_pit.x);
    let torso_radius = 0.5 * (right_pit.x - left_pit.x);
    for v in &mut points {
        v.x = (v.x - torso_centre) / torso_radius;
    }
    let left_shoulder = shoulder(&points, -1.0);
    let right_shoulder = shoulder(&points, 1.0);
    let neck = shoulder_high_point(&points);
    let hem = vertex(&points, |p| -p.y + (p.x - neck.x).abs());
    if neck.y > 0.25 || hem.y < 0.8 || left_shoulder.y > 0.3 || right_shoulder.y > 0.3 {
        return None;
    }
    Some(Lines {
        chest,
        shoulder: [left_shoulder.pixel, right_shoulder.pixel],
        length: [neck.pixel, hem.pixel],
        sleeve: [right_shoulder.pixel, cuff.pixel],
    })
}

/// Check consistency between independent line estimates in the rectified
/// plane. A pattern that blends into the table can leave one connected stripe
/// instead of the torso. A tidy marker alone cannot expose this failure.
pub(crate) fn consistent(lines: Lines, plane: Option<Plane>) -> bool {
    let map = |pixel| plane.map_or(pixel, |p| p.metric(pixel));
    let [a, b] = lines.chest.map(map);
    let [c, d] = lines.shoulder.map(map);
    let [neck, hem] = lines.length.map(map);
    let chest = b.minus(a);
    let shoulder = d.minus(c);
    let width = chest.length();
    let offset = c.plus(d).minus(a.plus(b)).times(0.5);
    // Both transverse lines should be roughly parallel, centred on the
    // same torso and transverse to length. Avoid a body-size assumption.
    width > 0.0
        && shoulder.length() > 0.0
        && chest.unit().cross(shoulder.unit()).abs() < 0.25
        && offset.dot(chest.unit()).abs() < 0.2 * width
        && chest.unit().dot(hem.minus(neck).unit()).abs() < 0.30
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_skewed_or_offset_lines_on_a_fragmented_pattern() {
        let lines = Lines {
            chest: [[20., 30.], [80., 30.]],
            shoulder: [[24., 12.], [76., 12.]],
            length: [[55., 5.], [55., 92.]],
            sleeve: [[76., 12.], [95., 30.]],
        };
        assert!(consistent(lines, None));
        assert!(!consistent(
            Lines {
                shoulder: [[24., 6.], [76., 25.]],
                ..lines
            },
            None
        ));
        assert!(!consistent(
            Lines {
                chest: [[22., 30.], [47., 30.]],
                ..lines
            },
            None
        ));
        assert!(!consistent(
            Lines {
                length: [[55., 5.], [93., 86.]],
                ..lines
            },
            None
        ));
    }
}
