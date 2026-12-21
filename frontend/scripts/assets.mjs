import { readFile } from 'node:fs/promises'
import sharp from 'sharp'

// Add a known virtual ruler to the two illustrative, scale-free garment examples.
// Synthetic scale is explicit and never used for physical validation.
for (const [name, pixelsPerCm, left, top] of [
  ['camp', 13.6, 46, 44],
  ['stripe', 15.6, 23, 20],
]) {
  const width = 15 * pixelsPerCm
  const height = 10 * pixelsPerCm
  const marker =
    Buffer.from(`<svg width="${width}" height="${height}" viewBox="0 0 150 100" xmlns="http://www.w3.org/2000/svg">
    <path fill="white" stroke="#181818" stroke-width="4" d="M2 2H148V98H2Z"/>
    <path stroke="#181818" stroke-width="1.2" d="M50 50h50m-50-5v10m50-10v10"/>
  </svg>`)
  const source = sharp('public/samples/' + name + '.webp')
  await source
    .composite([{ input: marker, left, top }])
    .jpeg({ quality: 91 })
    .toFile('public/samples/' + name + '-scan.jpg')
}

const mark = (await readFile('public/pocket.svg', 'utf8')).replace(
  '<svg ',
  '<svg x="80" y="80" width="352" height="352" ',
)
const icon = Buffer.from(
  `<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512"><rect fill="#faf9f4" width="100%" height="100%"/>${mark}</svg>`,
)
for (const size of [180, 192, 512]) {
  await sharp(icon)
    .resize(size)
    .png()
    .toFile('public/icon-' + size + '.png')
}
