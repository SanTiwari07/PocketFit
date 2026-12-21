import { execFileSync } from 'node:child_process'
import { writeFile } from 'node:fs/promises'
import { resolve } from 'node:path'

// Only the two checked-in examples are eligible. No user files, media data or
// service calls are required to refresh the static homepage annotations.
const binary = resolve(
  '../backend/target/release/pocketfit-vision' + (process.platform === 'win32' ? '.exe' : ''),
)
const output = {}
for (const name of ['camp', 'stripe']) {
  const input =
    JSON.stringify({
      image_path: 'public/samples/' + name + '-scan.jpg',
      category: 'top',
      reference: 'target',
    }) + '\n'
  const scan = JSON.parse(execFileSync(binary, [], { input, encoding: 'utf8', windowsHide: true }))
  if (!scan.measurements?.chest || !scan.measurements.length)
    throw Error('No stable measurements for ' + name)
  const normalize = (points) =>
    points.map(([x, y]) => [
      Math.round((x * 1000) / scan.width),
      Math.round((y * 1000) / scan.height),
    ])
  output[name] = {
    width: scan.measurements.chest,
    length: scan.measurements.length,
    chestLine: normalize(scan.lines.chest),
    lengthLine: normalize(scan.lines.length),
  }
}
await writeFile('src/sample-readings.json', JSON.stringify(output, null, 2) + '\n')
