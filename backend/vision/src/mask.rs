//! Bounded preview masks. Fit illumination from the corners of a plain backdrop.
use image::{RgbImage, imageops::thumbnail};

use crate::Point;
use crate::geometry::Vec2;

pub(crate) struct Preview {
    pub image: RgbImage,
    pub width: usize,
    pub height: usize,
    pub scale: Point,
    pub contrast: Vec<u8>,
    pub noise: u8,
}

fn median_corner(image: &RgbImage, x: u32, y: u32, span: u32) -> [i32; 3] {
    let mut channels: [Vec<u8>; 3] = std::array::from_fn(|_| Vec::new());
    for row in y..y + span {
        for column in x..x + span {
            let pixel = image.get_pixel(column, row);
            for (i, channel) in channels.iter_mut().enumerate() {
                channel.push(pixel[i]);
            }
        }
    }
    channels.map(|mut values| {
        let middle = values.len() / 2;
        i32::from(*values.select_nth_unstable(middle).1)
    })
}

impl Preview {
    pub fn new(input: &RgbImage) -> Self {
        let (width, height) = input.dimensions();
        let factor = (1024.0 / f64::from(width.max(height))).min(1.0);
        let w = (f64::from(width) * factor).round() as u32;
        let h = (f64::from(height) * factor).round() as u32;
        let image = if factor < 1.0 {
            thumbnail(input, w, h)
        } else {
            input.clone()
        };
        let scale = [
            f64::from(width) / f64::from(w),
            f64::from(height) / f64::from(h),
        ];
        let span = (w.min(h) / 40).max(2);
        let [tl, tr, bl, br] = [(0, 0), (w - span, 0), (0, h - span), (w - span, h - span)]
            .map(|(x, y)| median_corner(&image, x, y, span));
        let width = w as usize;
        let height = h as usize;
        let mut contrast = Vec::with_capacity(width * height);
        let mut border = Vec::new();
        for (y, row) in image.as_raw().chunks_exact(width * 3).enumerate() {
            let left: [i32; 3] =
                std::array::from_fn(|i| tl[i] + (bl[i] - tl[i]) * y as i32 / h as i32);
            let right: [i32; 3] =
                std::array::from_fn(|i| tr[i] + (br[i] - tr[i]) * y as i32 / h as i32);
            for (x, pixel) in row.as_chunks::<3>().0.iter().enumerate() {
                let mut difference = 0;
                for c in 0..3 {
                    let expected = left[c] + (right[c] - left[c]) * x as i32 / w as i32;
                    difference = difference.max((i32::from(pixel[c]) - expected).unsigned_abs());
                }
                contrast.push(difference as u8);
                if x == 0 || x == width - 1 || y == 0 || y == height - 1 {
                    border.push(difference as u8);
                }
            }
        }
        let percentile = border.len() * 9 / 10;
        let noise = *border.select_nth_unstable(percentile).1;
        Self {
            image,
            width,
            height,
            scale,
            contrast,
            noise,
        }
    }

    pub fn original(&self, p: Point) -> Point {
        [
            (p[0] + 0.5) * self.scale[0] - 0.5,
            (p[1] + 0.5) * self.scale[1] - 0.5,
        ]
    }

    pub fn local(&self, p: Point) -> Point {
        [
            (p[0] + 0.5) / self.scale[0] - 0.5,
            (p[1] + 0.5) / self.scale[1] - 0.5,
        ]
    }

    /// Complement colour segmentation with edges, e.g. white paper near a light table.
    pub fn edges(&self) -> Vec<u8> {
        let mut edges = vec![0; self.width * self.height];
        let pixels = self.image.as_raw();
        let stride = 3 * self.width;
        let minimum = self.noise.saturating_mul(2).clamp(23, 68);
        for y in 1..self.height - 1 {
            for x in 1..self.width - 1 {
                let index = y * self.width + x;
                for c in 3 * index..3 * index + 3 {
                    let dx = pixels[c - 3].abs_diff(pixels[c + 3]);
                    let dy = pixels[c - stride].abs_diff(pixels[c + stride]);
                    if dx.max(dy) >= minimum {
                        edges[index] = 1;
                        break;
                    }
                }
            }
        }
        edges
    }

    /// A square morphological closing in O(pixels) using summed-area tables.
    pub fn close(&self, mut mask: Vec<u8>, radius: usize) -> Vec<u8> {
        let stride = self.width + 1;
        let mut sum = vec![0_u32; stride * (self.height + 1)];
        for dilate in [true, false] {
            for y in 0..self.height {
                let mut running = 0;
                for x in 0..self.width {
                    running += u32::from(mask[y * self.width + x]);
                    sum[(y + 1) * stride + x + 1] = sum[y * stride + x + 1] + running;
                }
            }
            for y in 0..self.height {
                let top = y.saturating_sub(radius).min(self.height);
                let bottom = (y + radius + 1).min(self.height);
                for x in 0..self.width {
                    let left = x.saturating_sub(radius);
                    let right = (x + radius + 1).min(self.width);
                    let count = sum[bottom * stride + right] + sum[top * stride + left]
                        - sum[top * stride + right]
                        - sum[bottom * stride + left];
                    mask[y * self.width + x] = if dilate {
                        u8::from(count > 0)
                    } else {
                        u8::from(count as usize == (right - left) * (bottom - top))
                    };
                }
            }
        }
        mask
    }

    /// Visit each pixel at most once. Retain only the largest connected regions.
    pub fn components(&self, mut mask: Vec<u8>, max_count: usize) -> Vec<Vec<usize>> {
        let width = self.width;
        let mut regions: Vec<Vec<usize>> = Vec::new();
        let mut frontier = Vec::new();
        for seed in 0..mask.len() {
            if mask[seed] == 0 {
                continue;
            }
            mask[seed] = 0;
            frontier.clear();
            frontier.push(seed);
            let mut head = 0;
            while head < frontier.len() {
                let i = frontier[head];
                head += 1;
                let x = i % width;
                let y = i / width;
                for row in y.saturating_sub(1)..=(y + 1).min(self.height - 1) {
                    let first = row * width + x.saturating_sub(1);
                    let last = row * width + (x + 1).min(width - 1);
                    for (offset, bit) in mask[first..=last].iter_mut().enumerate() {
                        if *bit != 0 {
                            *bit = 0;
                            frontier.push(first + offset);
                        }
                    }
                }
            }
            if frontier.len() >= 36 {
                let index = regions.partition_point(|r| r.len() > frontier.len());
                if index < max_count {
                    regions.insert(index, frontier.clone());
                    regions.truncate(max_count);
                }
            }
        }
        regions
    }

    pub fn point(&self, i: usize) -> Point {
        [(i % self.width) as f64, (i / self.width) as f64]
    }
}

/// The four diagonal extremes in a component's principal axes form a corner seed.
/// Refit the four edges at original resolution before using it for calibration.
pub(crate) fn corner_seed(preview: &Preview, region: &[usize]) -> [Point; 4] {
    let count = region.len() as f64;
    let centre = region
        .iter()
        .fold([0.0, 0.0], |p, &i| p.plus(preview.point(i)))
        .times(1.0 / count);
    let (mut xx_yy, mut xy) = (0.0, 0.0);
    for &i in region {
        let [x, y] = preview.point(i).minus(centre);
        xx_yy += x * x - y * y;
        xy += x * y;
    }
    let angle = 0.5 * (2.0 * xy).atan2(xx_yy);
    let horizontal = [angle.cos(), angle.sin()];
    let vertical = horizontal.normal();
    let diagonals = [
        horizontal.plus(vertical).times(-1.0),
        horizontal.minus(vertical),
        horizontal.plus(vertical),
        vertical.minus(horizontal),
    ];
    let mut best = [f64::NEG_INFINITY; 4];
    let mut corners = [[0.0, 0.0]; 4];
    for &i in region {
        let p = preview.point(i);
        for (j, axis) in diagonals.iter().enumerate() {
            let value = axis.dot(p);
            if value > best[j] {
                best[j] = value;
                corners[j] = p;
            }
        }
    }
    corners.map(|p| preview.original(p))
}
