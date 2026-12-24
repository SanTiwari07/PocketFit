import { readdir, readFile, writeFile } from 'node:fs/promises'
import { createHash } from 'node:crypto'

// Only immutable build outputs go into the offline shell. Never cache HTML from a
// session route, API responses, user assets or signed URLs.
const files = (await readdir('dist', { recursive: true, withFileTypes: true }))
  .filter((file) => file.isFile() && file.name !== 'sw.js')
  .map((file) =>
    (file.parentPath + '/' + file.name).replaceAll('\\', '/').replace(/^.*?dist\//, '/'),
  )
  // Full-size portraits are only needed for a live preview, which requires a connection.
  .filter((path) => !/^\/people\/[a-z]+\.jpg$/.test(path))
  .sort()
const hash = createHash('sha256')
for (const path of files) hash.update(path).update(await readFile('dist' + path))
const worker = await readFile('scripts/worker.js', 'utf8')
const version = hash.update(worker).digest('hex').slice(0, 16)
await writeFile(
  'dist/sw.js',
  `const CACHE = 'pocketfit-${version}'\nconst SHELL = ${JSON.stringify(files)}\n${worker}`,
)
