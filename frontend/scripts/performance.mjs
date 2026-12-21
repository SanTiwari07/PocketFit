import { cpus } from 'node:os'
import { execFileSync } from 'node:child_process'
import { mkdir, writeFile, readFile } from 'node:fs/promises'
import { button, inDemo, mobile, open, settled } from './demo-server.mjs'

const round = (x) => Math.round(x * 10) / 10
const times = {
  recorded_utc: new Date().toISOString(),
  platform: process.platform + ' ' + process.arch,
  cpu: cpus()[0].model.trim(),
  node: process.version,
  viewport: mobile.viewport,
  description:
    'Local Chromium, touch emulation, synthetic camp shirt, no provider. Cold and warm refer to browser storage. Ready includes image decode, fonts and two frames. All durations in ms.',
  service_worker: (await readFile('dist/sw.js', 'utf8'))
    .split('\n')[0]
    .match(/pocketfit-[0-9a-f]+/)[0],
  launches_ms: [],
  runs: [],
}
function memory(pid) {
  if (process.platform !== 'win32') return null
  // Windows peak working set since this process started. No user or device IDs.
  const bytes = execFileSync(
    'powershell.exe',
    ['-NonInteractive', '-Command', '(Get-Process -Id ' + Number(pid) + ').PeakWorkingSet64'],
    { windowsHide: true, encoding: 'utf8' },
  )
  return round(Number(bytes.trim()) / 1048576)
}
async function testRun(browser, slow) {
  const page = await browser.newPage(mobile)
  try {
    if (slow) {
      const session = await page.context().newCDPSession(page)
      await session.send('Network.enable')
      await session.send('Network.emulateNetworkConditions', {
        offline: false,
        latency: 120,
        downloadThroughput: 1_600_000 / 8,
        uploadThroughput: 750_000 / 8,
      })
      times.throttle = '120 ms latency, 1.6 Mbit/s down, 750 kbit/s up. Browser emulation only.'
    }
    page.setDefaultNavigationTimeout(60000)
    await open(page)
    const perf = () =>
      page.evaluate(() => ({
        ready_ms: Math.round(performance.now()),
        first_contentful_paint_ms: Math.round(
          performance.getEntriesByName('first-contentful-paint')[0]?.startTime ?? 0,
        ),
        document_from_worker: performance.getEntriesByType('navigation')[0].workerStart > 0,
      }))
    const cold = await perf()
    await page.evaluate(async () => {
      await navigator.serviceWorker.ready
    })
    await page.reload()
    await button(page, 'Try a sample').waitFor()
    await settled(page)
    const warm = await perf()
    if (!warm.document_from_worker) throw Error('Reload did not reach the offline worker')
    const start = performance.now()
    await button(page, 'Try a sample').click()
    await page.waitForURL('**/#edit', { timeout: 60000 })
    await button(page, 'Check sample fit').waitFor()
    await settled(page)
    const toEditor = round(performance.now() - start)
    const next = performance.now()
    await button(page, 'Check sample fit').click()
    await page.waitForURL('**/#result')
    await settled(page)
    const toFit = round(performance.now() - next)
    const network = await page.evaluate(() =>
      performance
        .getEntriesByType('resource')
        .filter((r) => r.name.endsWith('/api/garment/measure') || r.name.endsWith('/api/fit'))
        .map((r) => [new URL(r.name).pathname, Math.round(r.duration)]),
    )
    if (network.length !== 2) throw Error('Missing real API timing')
    times.runs.push({
      throttled: slow,
      cold,
      warm,
      click_to_editor_ms: toEditor,
      click_to_fit_ms: toFit,
      http_ms: Object.fromEntries(network),
    })
  } finally {
    await page.close()
  }
}

for (let i = 0; i < 3; i++)
  await inDemo(async (browser, { startupMs, pid }) => {
    times.chromium = browser.version()
    times.launches_ms.push(round(startupMs))
    if (i !== 2) return
    for (let n = 0; n < 5; n++) await testRun(browser, false)
    await testRun(browser, true)
    times.rust_peak_working_set_mib = memory(pid)
  })
await mkdir('../evaluation/private', { recursive: true })
const dest = process.argv[2] ?? '../evaluation/private/runtime.json'
await writeFile(dest, JSON.stringify(times, null, 2) + '\n')
console.log('Recorded', times.runs.length, 'runs at', dest)
