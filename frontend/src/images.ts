import type { Point } from './model'
import { ApiError } from './api'

export type Crop = [number, number, number, number]
export const full: Crop = [0, 0, 1, 1]
export function clamp(v: number, min: number, max: number) {
  return Math.max(min, Math.min(max, v))
}
export function pointer(
  event: { clientX: number; clientY: number },
  node: Element,
  w = 1,
  h = 1,
): Point {
  const box = node.getBoundingClientRect()
  return [
    clamp((event.clientX - box.left) / box.width, 0, 1) * w,
    clamp((event.clientY - box.top) / box.height, 0, 1) * h,
  ]
}
export function cropCorner(crop: Crop, i: number, pos: Point): Crop {
  const next: Crop = [...crop]
  const right = i === 1 || i === 2
  const bottom = i >= 2
  next[right ? 2 : 0] = clamp(pos[0], right ? crop[0] + 0.15 : 0, right ? 1 : crop[2] - 0.15)
  next[bottom ? 3 : 1] = clamp(pos[1], bottom ? crop[1] + 0.15 : 0, bottom ? 1 : crop[3] - 0.15)
  return next
}
export const dataUrl = (blob: Blob) =>
  new Promise<string>((resolve, reject) => {
    const reader = new FileReader()
    reader.onload = () => resolve(String(reader.result))
    reader.onerror = () =>
      reject(new ApiError('Couldn’t read this image. Try another file.', 'read', 0))
    reader.readAsDataURL(blob)
  })
const fail = (msg: string) => new ApiError(msg, 'image', 0)
export async function loadPhoto(blob: Blob) {
  if (!['image/png', 'image/jpeg', 'image/webp'].includes(blob.type) || blob.size > 20_000_000)
    throw fail('Choose a JPEG, PNG or WebP photo under 20 MB.')
  const image = new Image()
  const url = URL.createObjectURL(blob)
  try {
    image.src = url
    await image.decode()
    if (image.naturalWidth * image.naturalHeight > 48_000_000)
      throw fail('This photo is too large. Choose one up to 48 megapixels.')
    return await drawPhoto(image, image.naturalWidth, image.naturalHeight)
  } catch (e) {
    if (e instanceof ApiError) throw e
    throw fail('Couldn’t read this photo. Choose another JPEG, PNG or WebP.')
  } finally {
    URL.revokeObjectURL(url)
  }
}

// Drawing into a clean canvas normalizes browser orientation and removes input metadata.
export async function drawPhoto(
  source: CanvasImageSource,
  width: number,
  height: number,
  crop: Crop = full,
  limit = 2048,
) {
  const [l, t, r, b] = crop
  const w = (r - l) * width,
    h = (b - t) * height
  if (!Number.isFinite(w + h) || Math.min(w, h) < 128)
    throw fail('Keep a larger area of the photo. Each side needs at least 128 pixels.')
  const scale = Math.min(1, limit / Math.max(w, h))
  const canvas = document.createElement('canvas')
  canvas.width = Math.round(w * scale)
  canvas.height = Math.round(h * scale)
  if (Math.min(canvas.width, canvas.height) < 128) throw fail('Use a less narrow crop.')
  const ctx = canvas.getContext('2d')
  if (!ctx) throw fail('Can’t prepare the image. Try a smaller photo or type its measurements.')
  ctx.fillStyle = '#fff'
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  ctx.drawImage(source, l * width, t * height, w, h, 0, 0, canvas.width, canvas.height)
  for (const quality of [0.93, 0.82, 0.72]) {
    const blob = await new Promise<Blob | null>((resolve) =>
      canvas.toBlob(resolve, 'image/jpeg', quality),
    )
    if (blob && blob.size <= 4_000_000) return { file: blob, src: await dataUrl(blob) }
  }
  throw fail('This photo is still too large. Try cropping it or using a smaller file.')
}
export type Photo = Awaited<ReturnType<typeof drawPhoto>>

export function tiltFromAngles(beta: number | null, gamma: number | null) {
  if (beta == null || gamma == null || !Number.isFinite(beta + gamma)) return undefined
  return (
    (Math.acos(clamp(Math.cos((beta * Math.PI) / 180) * Math.cos((gamma * Math.PI) / 180), -1, 1)) *
      180) /
    Math.PI
  )
}
