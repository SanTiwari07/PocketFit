import { emptyDimensions, mapZones, references } from './model'
import type { Corners, Dimensions, Geometry, Point, Reference } from './model'

const sub = ([x, y]: Point, [u, v]: Point): Point => [x - u, y - v]
const cross = ([x, y]: Point, [u, v]: Point) => x * v - y * u

// Immediate editor feedback. The server recomputes and validates the final transform,
// cutout and uncertainty before fit. Only coordinates are projected, never the pixels.
export function projection(corners: Corners, ref: Reference) {
  const [a, b, c, d] = corners
  const x = sub(b, a),
    y = sub(d, a),
    det = cross(x, y)
  if (Math.abs(det) < 1) return null
  const edges = corners.map((p, i) => sub(corners[(i + 1) % 4], p))
  if (edges.some((p, i) => cross(p, edges[(i + 1) % 4]) * det <= 0)) return null
  const lengths = edges.map((p) => Math.hypot(...p))
  const [width, height] = references[ref].cm
  const ratio = (((lengths[0] + lengths[2]) / (lengths[1] + lengths[3])) * height) / width
  if (ratio < 0.8 || ratio > 1.22 || Math.min(...lengths) < 22) return null
  const local = (p: Point): Point => [cross(sub(p, a), y) / det, cross(x, sub(p, a)) / det]
  const [u, v] = local(c)
  return (p: Point): Point => {
    const [i, j] = local(p)
    const denom = 1 - (i * (1 - v)) / u - (j * (1 - u)) / v
    if (denom < 0.01) return [NaN, NaN]
    return [(i * width * (u + v - 1)) / (u * denom), (j * height * (u + v - 1)) / (v * denom)]
  }
}

export function measurePreview({ lines, corners }: Geometry, ref: Reference): Dimensions {
  const project = projection(corners, ref)
  if (!project) return emptyDimensions()
  return mapZones((zone) => {
    const [a, b] = lines[zone]
    const length = Math.hypot(...sub(project(a), project(b)))
    return Number.isFinite(length) && length >= 1 && length <= 200 ? length : null
  })
}

export function defaultCorners(width: number, height: number, ref: Reference): Corners {
  const [w, h] = references[ref].cm
  const left = width * 0.06,
    top = height * 0.06,
    side = Math.min(width * 0.24, (height * 0.28 * w) / h)
  return [
    [left, top],
    [left + side, top],
    [left + side, top + (side * h) / w],
    [left, top + (side * h) / w],
  ]
}
