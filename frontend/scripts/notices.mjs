import { readFile, writeFile } from 'node:fs/promises'

// Copy the actual notices distributed with application code, icons and fonts.
// Exclude build/test tools and type-only dependencies from the browser bundle.
const read = (file) => readFile(file, 'utf8')
const project = JSON.parse(await read('package.json'))
const notices = [await read('../LICENSE')]
for (const name of [...Object.keys(project.dependencies), 'scheduler', 'vite']) {
  const dir = 'node_modules/' + name + '/'
  const { version } = JSON.parse(await read(dir + 'package.json'))
  const licence = name === 'idb-keyval' ? 'LICENCE' : name === 'vite' ? 'LICENSE.md' : 'LICENSE'
  const content = await read(dir + licence)
  notices.push(name + ' ' + version + '\n\n' + content.trim())
}
await writeFile('dist/notices.txt', notices.join('\n\n' + '—'.repeat(42) + '\n\n') + '\n')
