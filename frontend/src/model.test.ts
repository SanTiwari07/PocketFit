import { describe, expect, it } from 'vitest'
import {
  compareZone,
  fitInput,
  emptyDimensions,
  display,
  toCm,
  invalid,
  sampleProfiles,
  mapZones,
} from './model'
import { cropCorner, full, tiltFromAngles } from './images'
import { defaultCorners, measurePreview, projection } from './geometry'
import type { Corners, Lines, Point } from './model'

describe('measurement units and validation', () => {
  it('flags overlapping garment widths and preserves missing or incomparable zones', () => {
    const a = {
      category: 'top',
      source: 'manual',
      stretch: 'none',
      measurements: { ...emptyDimensions(), chest: 51 },
      uncertainty: mapZones(() => 0.5),
    } as const
    const b = { ...a, measurements: { ...a.measurements, chest: 52 } }
    expect(compareZone(a, b, 'chest')).toEqual({ difference: 1, margin: 1, overlap: true })
    expect(compareZone(b, a, 'chest')?.difference).toBe(-1)
    expect(compareZone(b, a, 'length')).toBeNull()
    expect(compareZone(a, { ...b, uncertainty: emptyDimensions() }, 'chest')?.margin).toBeNull()
  })
  it('keeps metric precision separate from a rounded display', () => {
    expect(toCm(21.25, 'in')).toBeCloseTo(53.975, 8)
    expect(display(53.975, 'in')).toBe('21.3')
    expect(display(53.975, 'cm')).toBe('54')
    expect(toCm(99.1234, 'cm')).toBe(99.1234)
  })
  it('accepts missing optional zones and distinguishes doubled chest size', () => {
    const values = emptyDimensions()
    expect(invalid(values)).toBe('chest')
    values.chest = 160
    expect(invalid(values, true)).toBeUndefined()
    expect(invalid(values)).toBe('chest')
    values.shoulder = NaN
    expect(invalid(values, true)).toBe('shoulder')
  })
  it('never puts a nickname in a fit request', () => {
    const safe = fitInput(sampleProfiles[0], {
      category: 'top',
      source: 'manual',
      stretch: 'none',
      measurements: { ...emptyDimensions(), chest: 53.5 },
      uncertainty: mapZones(() => 0.5),
    })
    expect(safe.profile).not.toHaveProperty('name')
    expect(safe.unit).toBe('cm')
    expect(safe.garment.measurements.chest).toBe(53.5)
  })
})
describe('editor coordinates', () => {
  it('maps the same synthetic physical points through a perspective camera', () => {
    const image = (x: number, y: number): Point => [
      (12 * x + 3 * y + 30) / (1 + 0.001 * x + 0.001 * y),
      (1.2 * x + 12 * y + 100) / (1 + 0.001 * x + 0.001 * y),
    ]
    const corners: Corners = [image(0, 0), image(15, 0), image(15, 10), image(0, 10)]
    const lines: Lines = {
      chest: [image(22, 35), image(74, 35)],
      length: [image(34, 0), image(34, 66)],
      shoulder: [image(24, 1), image(68, 1)],
      sleeve: [image(24, 1), image(12, 17)],
    }
    const r = measurePreview({ corners, lines }, 'target')
    expect(r.chest).toBeCloseTo(52, 6)
    expect(r.length).toBeCloseTo(66, 6)
    expect(r.shoulder).toBeCloseTo(44, 6)
    expect(r.sleeve).toBeCloseTo(20, 6)
  })
  it('rejects singular, crossed, tiny or reversed-side targets', () => {
    expect(
      projection(
        [
          [1, 2],
          [1, 2],
          [1, 2],
          [1, 2],
        ],
        'card',
      ),
    ).toBeNull()
    expect(
      projection(
        [
          [0, 0],
          [150, 100],
          [150, 0],
          [0, 100],
        ],
        'target',
      ),
    ).toBeNull()
    expect(
      projection(
        [
          [0, 0],
          [15, 0],
          [15, 10],
          [0, 10],
        ],
        'target',
      ),
    ).toBeNull()
    expect(
      projection(
        [
          [0, 0],
          [0, 100],
          [150, 100],
          [150, 0],
        ],
        'target',
      ),
    ).toBeNull()
  })
  it.each(['target', 'card', 'a4'] as const)('initial %s handles stay on the photo', (ref) => {
    const points = defaultCorners(600, 900, ref)
    expect(points.every(([x, y]) => x > 0 && x < 600 && y > 0 && y < 900)).toBe(true)
    expect(projection(points, ref)).toBeTruthy()
  })
  it('keeps a crop inside the frame without flipping corners', () => {
    expect(cropCorner(full, 0, [-0.3, 0.2])).toEqual([0, 0.2, 1, 1])
    expect(cropCorner(full, 2, [0, 0.5])).toEqual([0, 0, 0.15, 0.5])
    expect(full).toEqual([0, 0, 1, 1])
  })
  it('does not treat a missing sensor as level', () => {
    expect(tiltFromAngles(null, 0)).toBeUndefined()
    expect(tiltFromAngles(0, 0)).toBe(0)
    expect(tiltFromAngles(30, 0)).toBeCloseTo(30)
    expect(tiltFromAngles(0, 90)).toBeCloseTo(90)
  })
})
