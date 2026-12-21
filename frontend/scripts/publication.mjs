import { readFile } from 'node:fs/promises'
import { extname } from 'node:path'

export const ink = '#18221d'
export const forest = '#115642'
export const paper = '#fbfaf6'

const types = {
  '.woff2': 'font/woff2',
  '.png': 'image/png',
  '.webp': 'image/webp',
  '.svg': 'image/svg+xml',
  '.jpg': 'image/jpeg',
}
export async function dataUri(file) {
  const mime = types[extname(file)]
  if (!mime) throw Error('Unknown media type for ' + file)
  return 'data:' + mime + ';base64,' + (await readFile(file)).toString('base64')
}

export const logo = await dataUri('public/pocket.svg')
export const fontCSS = (
  await Promise.all(
    [
      ['DM Sans', 'normal', 'dm-sans', 'wght'],
      ['Newsreader', 'normal', 'newsreader', 'standard'],
      ['Newsreader', 'italic', 'newsreader', 'standard'],
    ].map(async ([face, style, slug, set]) => {
      const font = await dataUri(
        `node_modules/@fontsource-variable/${slug}/files/${slug}-latin-${set}-${style}.woff2`,
      )
      return `@font-face{font-family:'${face}';font-style:${style};font-weight:200 800;src:url('${font}') format('woff2')}`
    }),
  )
).join('\n')

export const escapeHtml = (s) =>
  s
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
export async function waitForPrint(page) {
  await page.evaluate(async () => {
    await document.fonts.ready
    await Promise.all([...document.images].map((i) => i.decode()))
    if (!document.fonts.check('500 32px Newsreader') || !document.fonts.check('500 18px "DM Sans"'))
      throw Error('Missing fonts')
  })
}
