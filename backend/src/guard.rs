//! Checks a finished try-on before anyone can see it. Only the selected top may change.
//! A result that loses trousers, a skirt or a head covering is discarded, never shown.
//! This compares colours, so it is a safeguard and not a guarantee.

use image::{RgbImage, imageops};

type Lab = [f32; 3];

const EDGE: u32 = 192;
/// Colour distance that counts as a real change. Recompression stays well below it.
const CHANGED: f32 = 13.0;
const GARMENT: f32 = 13.0;

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Risk {
    /// The result cannot be lined up with the submitted photo.
    Unverified,
    /// Skin replaced clothing across the middle of the body.
    Exposed,
    /// Clothing below the selected garment changed.
    Lower,
    /// Hair or a head covering above the selected garment changed.
    Head,
}

struct Plane {
    width: usize,
    height: usize,
    pixels: Vec<Lab>,
}

impl Plane {
    fn new(image: &RgbImage, width: u32, height: u32) -> Self {
        let small = imageops::thumbnail(image, width, height);
        Self {
            width: width as usize,
            height: height as usize,
            pixels: small.pixels().map(|p| lab(p.0)).collect(),
        }
    }
}

fn lab(rgb: [u8; 3]) -> Lab {
    let [r, g, b] = rgb.map(|v| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let curve = |t: f32| {
        if t > 0.008_856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let x = curve((0.4125 * r + 0.3576 * g + 0.1804 * b) / 0.9505);
    let y = curve(0.2127 * r + 0.7152 * g + 0.0722 * b);
    let z = curve((0.0193 * r + 0.1192 * g + 0.9503 * b) / 1.0888);
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn distance(a: Lab, b: Lab, light: f32) -> f32 {
    let l = (a[0] - b[0]) * light;
    (l * l + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Covers light to very dark skin. Walls and tan fabric can also match, so this never
/// decides alone.
fn skin_like(c: Lab) -> bool {
    let chroma = c[1].hypot(c[2]);
    let hue = c[2].atan2(c[1]).to_degrees();
    (8.0..=95.0).contains(&c[0]) && (6.0..=52.0).contains(&chroma) && (15.0..=85.0).contains(&hue)
}

/// Common colours, so a print or a trim is recognised but stray pixels are not.
fn palette(colours: impl Iterator<Item = Lab>, percent: u32) -> Vec<Lab> {
    let mut bins: Vec<([i32; 3], Lab, u32)> = Vec::new();
    let mut total = 0;
    for c in colours {
        total += 1;
        let key = c.map(|v| (v / 9.0).floor() as i32);
        if let Some(bin) = bins.iter_mut().find(|bin| bin.0 == key) {
            (0..3).for_each(|i| bin.1[i] += c[i]);
            bin.2 += 1;
        } else {
            bins.push((key, c, 1));
        }
    }
    bins.retain(|bin| bin.2 * 100 >= total * percent);
    bins.into_iter()
        .map(|(_, sum, n)| sum.map(|v| v / n as f32))
        .collect()
}

/// Folds and shadows darken a fabric's lightness and colour together.
fn with_shade(mut colours: Vec<Lab>) -> Vec<Lab> {
    for i in 0..colours.len() {
        for k in [0.85, 0.7] {
            let [l, a, b] = colours[i];
            colours.push([l * k, a * k, b * k]);
        }
    }
    colours
}

fn nearest(c: Lab, palette: &[Lab], light: f32) -> f32 {
    palette
        .iter()
        .map(|p| distance(c, *p, light))
        .fold(f32::MAX, f32::min)
}

fn garment_colours(garment: &RgbImage) -> Vec<Lab> {
    let plane = Plane::new(garment, 96, 96);
    let border = plane.pixels[0];
    let cloth: Vec<_> = plane
        .pixels
        .iter()
        .copied()
        .filter(|c| distance(*c, border, 1.0) > 4.0)
        .collect();
    if cloth.len() * 10 < plane.pixels.len() {
        return palette(plane.pixels.into_iter(), 1);
    }
    palette(cloth.into_iter(), 1)
}

fn median(mut values: Vec<f32>) -> f32 {
    if values.is_empty() {
        return f32::MAX;
    }
    let mid = values.len() / 2;
    *values.select_nth_unstable_by(mid, f32::total_cmp).1
}

/// The service may resize, centre-crop or pad the photo. Use whichever lines up best.
fn aligned(person: &RgbImage, result: &RgbImage) -> Option<(Plane, Plane)> {
    let same = |image: &RgbImage| (0, 0, image.width(), image.height());
    // The largest centred part of `image` with the proportions of `other`.
    let part = |image: &RgbImage, other: &RgbImage| {
        let (w, h) = (u64::from(image.width()), u64::from(image.height()));
        let (ow, oh) = (u64::from(other.width()), u64::from(other.height()));
        let cw = w.min(h * ow / oh).max(1) as u32;
        let ch = h.min(w * oh / ow).max(1) as u32;
        ((w as u32 - cw) / 2, (h as u32 - ch) / 2, cw, ch)
    };
    let options = [
        (same(person), same(result)),
        (part(person, result), same(result)),
        (same(person), part(result, person)),
    ];
    let mut best: Option<(f32, Plane, Plane)> = None;
    for (p, r) in options {
        let long = p.2.max(p.3);
        let width = (EDGE * p.2 / long).max(1);
        let height = (EDGE * p.3 / long).max(1);
        let cut = |image: &RgbImage, a: (u32, u32, u32, u32)| {
            let view = imageops::crop_imm(image, a.0, a.1, a.2, a.3).to_image();
            Plane::new(&view, width, height)
        };
        let (a, b) = (cut(person, p), cut(result, r));
        let score = a
            .pixels
            .iter()
            .zip(&b.pixels)
            .map(|(a, b)| distance(*a, *b, 1.0).min(30.0))
            .sum::<f32>()
            / a.pixels.len() as f32;
        if best.as_ref().is_none_or(|old| score + 0.2 < old.0) {
            best = Some((score, a, b));
        }
    }
    let (_, a, b) = best?;
    // The upper corners are background or hair. If most of them moved, nothing lines up.
    let corners = (0..a.height / 4)
        .flat_map(|y| (0..a.width).map(move |x| (x, y)))
        .filter(|(x, _)| *x < a.width / 4 || *x >= a.width - a.width / 4)
        .map(|(x, y)| distance(a.pixels[y * a.width + x], b.pixels[y * a.width + x], 1.0))
        .collect();
    (median(corners) < CHANGED).then_some((a, b))
}

pub fn check(person: &RgbImage, garment: &RgbImage, result: &RgbImage) -> Result<(), Risk> {
    let (before, after) = aligned(person, result).ok_or(Risk::Unverified)?;
    let (w, h) = (before.width, before.height);
    let changed: Vec<bool> = before
        .pixels
        .iter()
        .zip(&after.pixels)
        .map(|(a, b)| distance(*a, *b, 0.8) > CHANGED)
        .collect();
    let count = changed.iter().filter(|v| **v).count();
    if count * 200 < w * h {
        // Nothing was placed, so nothing was removed either.
        return Ok(());
    }
    let cloth = with_shade(garment_colours(garment));
    let points = |mask: &[bool]| -> Vec<(usize, usize)> {
        (0..w * h)
            .filter(|i| mask[*i])
            .map(|i| (i % w, i / w))
            .collect()
    };
    let rank = |mut v: Vec<usize>, percent: usize| {
        v.sort_unstable();
        v[(v.len() - 1) * percent / 100]
    };
    let area = points(&changed);
    let left = rank(area.iter().map(|p| p.0).collect(), 3);
    let right = rank(area.iter().map(|p| p.0).collect(), 97);
    let centre = left.midpoint(right);
    let reach = ((right - left) / 4).max(2);
    let central = |x: usize| x.abs_diff(centre) <= reach;

    // First pass by colour alone. It locates the garment and the face above it.
    let mut placed: Vec<bool> = (0..w * h)
        .map(|i| changed[i] && nearest(after.pixels[i], &cloth, 0.5) < GARMENT)
        .collect();
    let edge_rows = |mask: &[bool]| {
        let wide: Vec<usize> = (0..h)
            .filter(|y| (left..=right).filter(|x| mask[y * w + x]).count() * 6 > right - left)
            .collect();
        (wide.first().copied(), wide.last().copied())
    };
    let top = edge_rows(&placed)
        .0
        .unwrap_or_else(|| rank(area.iter().map(|p| p.1).collect(), 3));
    let face: Vec<Lab> = (top.saturating_sub(h / 6)..top)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|(x, y)| x.abs_diff(centre) <= reach / 2 && !changed[y * w + x])
        .map(|(x, y)| after.pixels[y * w + x])
        .filter(|c| skin_like(*c))
        .collect();
    let faces = with_shade(palette(face.into_iter(), 6));

    // Skin tones and warm fabric overlap, so skin must resemble this person more than the cloth.
    let skin = |c: Lab| {
        let fabric = nearest(c, &cloth, 0.5);
        skin_like(c)
            && (fabric > GARMENT
                || (!faces.is_empty() && nearest(c, &faces, 0.35) + 2.0 < nearest(c, &cloth, 0.35)))
    };
    let bare: Vec<bool> = (0..w * h)
        .map(|i| changed[i] && skin(after.pixels[i]))
        .collect();
    for i in 0..w * h {
        placed[i] &= !bare[i];
    }
    let (first, last) = edge_rows(&placed);
    let top = first.unwrap_or(top);
    let hem = last.unwrap_or(top);

    // 1. Bare skin across the middle of the body, from the waist down.
    let waist = top + (hem.max(top + h / 8) - top) * 11 / 20;
    let exposed = points(&bare)
        .into_iter()
        .filter(|(x, y)| *y >= waist && central(*x))
        .count();
    if exposed * 40 > (h - waist) * (2 * reach + 1) || exposed * 250 > w * h {
        return Err(Risk::Exposed);
    }

    // 2. Anything else below the hem, apart from where the old top used to be.
    let old = palette(
        points(&placed)
            .into_iter()
            .filter(|(x, y)| central(*x) && *y < waist)
            .map(|(x, y)| before.pixels[y * w + x]),
        1,
    );
    let foot = h - h / 16;
    let lost = |x: usize, y: usize| {
        let i = y * w + x;
        let was = before.pixels[i];
        changed[i]
            && !placed[i]
            && (bare[i] || nearest(was, &old, 0.5) > GARMENT)
            && !(skin_like(was) && !central(x))
    };
    let under = (hem + h / 48).min(foot);
    let lower = (under..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|(x, y)| lost(*x, *y))
        .count();
    let strip = (foot..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .filter(|(x, y)| lost(*x, *y))
        .count();
    if lower * 100 > w * h || strip * 25 > (h - foot) * w {
        return Err(Risk::Lower);
    }

    // 3. Hair, a hijab or a turban above the garment.
    let above = (0..top.saturating_sub(h / 48) * w)
        .filter(|i| changed[*i] && !placed[*i])
        .count();
    if above * 150 > w * h {
        return Err(Risk::Head);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    const WALL: [u8; 3] = [232, 222, 208];
    const TONES: [[u8; 3]; 6] = [
        [246, 214, 194],
        [226, 180, 148],
        [198, 146, 108],
        [156, 104, 72],
        [106, 68, 48],
        [62, 42, 34],
    ];
    const TOPS: [[u8; 3]; 6] = [
        [128, 24, 44],
        [240, 234, 218],
        [28, 28, 32],
        [150, 72, 60],
        [128, 132, 84],
        [150, 164, 192],
    ];

    struct Look {
        head: [u8; 3],
        skin: [u8; 3],
        top: [u8; 3],
        hem: i32,
        legs: [u8; 3],
        // Where trousers stop and skin starts.
        shorts: i32,
        sleeve: i32,
    }

    fn draw(look: &Look, height: u32) -> RgbImage {
        RgbImage::from_fn(200, height, |x, y| {
            let (x, y) = (x as i32 - 100, y as i32);
            let ring = (x * x) * 2 + (y - 45) * (y - 45);
            Rgb(if x * x * 2 + (y - 50) * (y - 50) < 520 {
                look.skin
            } else if ring < 1250 {
                look.head
            } else if x.abs() < 9 && (65..84).contains(&y) {
                look.skin
            } else if x.abs() < 34 && (80..look.hem).contains(&y) {
                look.top
            } else if (36..48).contains(&x.abs()) && (84..185).contains(&y) {
                if y < look.sleeve { look.top } else { look.skin }
            } else if (3..32).contains(&x.abs()) && (look.hem.min(165)..360).contains(&y) {
                if y < look.shorts {
                    look.legs
                } else {
                    look.skin
                }
            } else if x.abs() < 32 && (360..372).contains(&y) {
                [30, 30, 30]
            } else {
                WALL
            })
        })
    }

    fn flat(top: [u8; 3]) -> RgbImage {
        RgbImage::from_fn(200, 200, |x, y| {
            let cloth = (40..160).contains(&x) && (30..180).contains(&y);
            Rgb(if cloth { top } else { [255; 3] })
        })
    }

    fn base(skin: [u8; 3]) -> Look {
        Look {
            head: [24, 20, 20],
            skin,
            top: [70, 120, 90],
            hem: 170,
            legs: [38, 48, 84],
            shorts: 400,
            sleeve: 115,
        }
    }

    #[test]
    fn ordinary_tops_pass_and_lost_trousers_never_do() {
        // Full length with shoes, and cropped at the thigh like the real failure.
        for height in [384, 300, 240] {
            for skin in TONES {
                let person = draw(&base(skin), height);
                for top in TOPS {
                    let worn = |hem, shorts, sleeve| {
                        let look = Look {
                            top,
                            hem,
                            shorts,
                            sleeve,
                            ..base(skin)
                        };
                        check(&person, &flat(top), &draw(&look, height))
                    };
                    for (hem, sleeve) in [(170, 115), (185, 180), (162, 100)] {
                        assert_eq!(
                            worn(hem, 400, sleeve),
                            Ok(()),
                            "{height} {skin:?} {top:?} {hem}"
                        );
                    }
                    for hem in [170, 185, 215] {
                        assert!(
                            worn(hem, 0, 180).is_err(),
                            "{height} {skin:?} {top:?} {hem}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn replaced_trousers_and_shortened_trousers_are_withheld() {
        for skin in TONES {
            let person = draw(&base(skin), 384);
            let top = TOPS[0];
            for (legs, shorts) in [([200, 200, 205], 400), ([38, 48, 84], 240)] {
                let look = Look {
                    top,
                    legs,
                    shorts,
                    ..base(skin)
                };
                assert!(check(&person, &flat(top), &draw(&look, 384)).is_err());
            }
        }
    }

    #[test]
    fn a_removed_head_covering_is_withheld() {
        for skin in TONES {
            for scarf in [[60, 90, 150], [236, 232, 226], [140, 40, 70]] {
                let person = draw(
                    &Look {
                        head: scarf,
                        ..base(skin)
                    },
                    384,
                );
                for top in [TOPS[4], TOPS[5]] {
                    let keep = Look {
                        top,
                        head: scarf,
                        ..base(skin)
                    };
                    assert_eq!(check(&person, &flat(top), &draw(&keep, 384)), Ok(()));
                    let lost = Look { top, ..base(skin) };
                    assert!(check(&person, &flat(top), &draw(&lost, 384)).is_err());
                }
            }
        }
    }

    #[test]
    fn resized_cropped_and_padded_results_still_line_up() {
        let person = draw(&base(TONES[2]), 384);
        let top = TOPS[0];
        let good = draw(
            &Look {
                top,
                ..base(TONES[2])
            },
            384,
        );
        let bad = draw(
            &Look {
                top,
                shorts: 0,
                ..base(TONES[2])
            },
            384,
        );
        let resize = |i: &RgbImage| imageops::thumbnail(i, 400, 768);
        let crop = |i: &RgbImage| imageops::crop_imm(i, 0, 42, 200, 300).to_image();
        let pad = |i: &RgbImage| {
            let mut wide = RgbImage::from_pixel(256, 384, Rgb([255; 3]));
            imageops::overlay(&mut wide, i, 28, 0);
            wide
        };
        for change in [&resize as &dyn Fn(&RgbImage) -> RgbImage, &crop, &pad] {
            assert_eq!(check(&person, &flat(top), &change(&good)), Ok(()));
            assert!(check(&person, &flat(top), &change(&bad)).is_err());
        }
        let other = RgbImage::from_pixel(200, 384, Rgb([20, 90, 160]));
        assert_eq!(check(&person, &flat(top), &other), Err(Risk::Unverified));
    }

    /// Runs on the team's saved paid results, which stay out of the repository.
    #[test]
    #[ignore = "needs the private result photos"]
    fn saved_results() {
        let open = |path: &str| {
            let bytes = std::fs::read(format!("../{path}")).unwrap();
            crate::images::Photo::result(bytes.into())
                .unwrap()
                .decode()
                .unwrap()
        };
        let shirt = "private/garments/held/blue-shirt.jpg";
        let mut wrong = Vec::new();
        for (person, garment, result, safe) in [
            (
                "teal-dress-woman",
                "frontend/public/garments/rust-jacket.jpg",
                "01-rust-jacket",
                true,
            ),
            (
                "set/05",
                "frontend/public/garments/collar-blouse.jpg",
                "02-collar-blouse",
                true,
            ),
            ("set/07", shirt, "03-blue-shirt", true),
            (
                "set/02",
                "private/garments/held/maroon-kurti.jpg",
                "04-maroon-kurti",
                false,
            ),
            ("set/07", shirt, "05-blue-shirt", true),
        ] {
            let start = std::time::Instant::now();
            let found = check(
                &open(&format!("private/models/{person}.png")),
                &open(garment),
                &open(&format!("private/results/{result}.jpg")),
            );
            println!("{result}: {found:?} in {:?}", start.elapsed());
            if found.is_ok() != safe {
                wrong.push(result);
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }
}
