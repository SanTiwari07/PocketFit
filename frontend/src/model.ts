export const zones = ['chest', 'shoulder', 'length', 'sleeve'] as const
export type Zone = (typeof zones)[number]
export type Unit = 'cm' | 'in'
export type Category = 'top' | 'jacket'
export type Reference = 'target' | 'card' | 'a4'
export type Stretch = 'none' | 'stretch' | 'unknown'
export type Confidence = 'low' | 'medium' | 'high'
export type Point = [number, number]
export type Corners = [Point, Point, Point, Point]
export type Lines = Record<Zone, [Point, Point]>
export type Dimensions = Record<Zone, number | null>
export type Geometry = { corners: Corners; lines: Lines }

export const emptyDimensions = (): Dimensions => ({
  chest: null,
  shoulder: null,
  length: null,
  sleeve: null,
})
export function mapZones<T>(f: (key: Zone) => T): Record<Zone, T> {
  return { chest: f('chest'), shoulder: f('shoulder'), length: f('length'), sleeve: f('sleeve') }
}

export interface Profile {
  name: string
  kind: 'body' | 'reference'
  preference: 'slim' | 'regular' | 'relaxed'
  measurements: Dimensions
}
export interface Scan {
  id: string
  width: number
  height: number
  corners: Corners | null
  lines: Lines
  measurements: Dimensions
  uncertainty: Dimensions
  confidence: Confidence
  warnings: string[]
  cutout: string | null
  diagnostics: Record<string, number | string | boolean | null>
}
export interface Garment {
  category: Category
  stretch: Stretch
  source: 'manual' | 'scan' | 'mixed' | 'sample'
  measurements: Dimensions
  uncertainty: Dimensions
}
export interface FitZone {
  zone: Zone
  status: 'tight' | 'within' | 'loose' | 'uncertain' | 'unknown'
  actual: number | null
  baseline: number | null
  difference: number | null
  target: [number, number] | null
  uncertainty: number | null
  explanation: string
}
export interface Fit {
  verdict: 'suitable' | 'larger' | 'smaller' | 'uncertain' | 'skip'
  confidence: Confidence
  explanation: string
  zones: FitZone[]
}
export interface Health {
  status: 'ok'
  tryon_mode: 'mock' | 'live' | 'unavailable'
  access_required: boolean
}
export interface Job {
  id: string
  status: 'pending' | 'success' | 'failed'
  mode: 'mock' | 'live' | 'cached'
  image: string | null
  code: string | null
  message: string | null
  timing: { upload_ms: number | null; provider_ms: number | null; total_ms: number | null }
}

export interface GarmentInput {
  profile: Profile
  category: Category
  reference: Reference
  sample?: SampleId
  photo?: string
  scan?: Scan
}
export interface Result extends GarmentInput {
  garment: Garment
  fit: Fit
  overrides: Dimensions
}
export interface SavedItem {
  id: string
  name: string
  note: string
  time: number
  sample?: SampleId
  garment: Garment
  fit: Fit
  kind: Profile['kind']
  overrides: Dimensions
  thumbnail?: string
  preview?: string
}

export const zoneNames: Record<Zone, string> = {
  chest: 'Flat chest width',
  shoulder: 'Shoulder width',
  length: 'Body length',
  sleeve: 'Sleeve length',
}
export const zoneHelp: Record<Zone, string> = {
  chest:
    'Measure straight across the front just below the sleeves, from one underarm to the other.',
  shoulder:
    'Measure across the back between the shoulder seams. Leave blank for dropped or raglan sleeves.',
  length: 'Measure from the highest shoulder point beside the collar straight down to the hem.',
  sleeve: 'Measure from the outer shoulder seam to the cuff along the upper edge.',
}
export const references: Record<Reference, { name: string; size: string; cm: Point }> = {
  a4: { name: 'Blank A4 sheet', size: '297 × 210 mm', cm: [29.7, 21] },
  target: { name: 'Printed target', size: '150 × 100 mm', cm: [15, 10] },
  card: { name: 'Blank ID-1 · experimental', size: '85.60 × 53.98 mm', cm: [8.56, 5.398] },
}

export const samples = {
  camp: {
    name: 'Linen camp shirt',
    alt: 'Rust linen short-sleeve camp shirt laid flat',
    width: 53.12,
    length: 74.46,
    chest: 0.543,
    start: 0.209,
    end: 0.785,
    top: 0.11,
    hem: 0.918,
  },
  stripe: {
    name: 'Breton tee',
    alt: 'Navy and cream striped cotton T-shirt laid flat',
    width: 49.22,
    length: 71.43,
    chest: 0.505,
    start: 0.185,
    end: 0.797,
    top: 0.066,
    hem: 0.954,
  },
}
export type SampleId = keyof typeof samples
export const sampleProfiles: Profile[] = [
  {
    name: 'Mira',
    kind: 'body',
    preference: 'relaxed',
    measurements: { ...emptyDimensions(), chest: 86.8 },
  },
  {
    name: 'Eli',
    kind: 'body',
    preference: 'regular',
    measurements: { ...emptyDimensions(), chest: 108 },
  },
  {
    name: 'June',
    kind: 'body',
    preference: 'regular',
    measurements: { ...emptyDimensions(), chest: 96 },
  },
]
export const verdicts: Record<Fit['verdict'], string> = {
  suitable: 'Likely a good fit',
  larger: 'Try a roomier cut',
  smaller: 'Try a closer fit',
  uncertain: 'Check the measurements',
  skip: 'Consider another cut',
}
export const states: Record<FitZone['status'], string> = {
  within: 'In range',
  tight: 'Below range',
  loose: 'Above range',
  uncertain: 'Check again',
  unknown: 'No comparison',
}
export const toCm = (v: number, unit: Unit) => (unit === 'in' ? v * 2.54 : v)
export const display = (cm: number, unit: Unit) =>
  String(Number((unit === 'in' ? cm / 2.54 : cm).toFixed(1)))
export const distance = (cm: number | null, unit: Unit) =>
  cm == null ? '—' : `${display(cm, unit)} ${unit}`
export const rangeText = (range: Point, unit: Unit) =>
  `${display(range[0], unit)} to ${distance(range[1], unit)}`
export function bounds(zone: Zone, body = false): Point {
  if (zone === 'chest') return body ? [25, 280] : [12, 150]
  if (zone === 'shoulder') return [5, 120]
  return zone === 'length' ? [5, 200] : [1, 150]
}
export function invalid(values: Dimensions, body = false) {
  return zones.find((z) => {
    const v = values[z]
    const [min, max] = bounds(z, body)
    return v == null ? z === 'chest' : !Number.isFinite(v) || v < min || v > max
  })
}
export function fitInput(profile: Profile, garment: Garment) {
  const { kind, preference, measurements } = profile
  return { profile: { kind, preference, measurements }, garment, unit: 'cm' as const }
}

export function compareZone(a: Garment, b: Garment, zone: Zone) {
  const left = a.measurements[zone],
    right = b.measurements[zone]
  if (left == null || right == null) return null
  const u = a.uncertainty[zone],
    v = b.uncertainty[zone]
  const difference = right - left
  const margin = u == null || v == null ? null : u + v
  return { difference, margin, overlap: margin != null && Math.abs(difference) <= margin + 1e-8 }
}
