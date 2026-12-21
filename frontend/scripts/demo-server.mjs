import { spawn } from 'node:child_process'
import { resolve } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { chromium } from '@playwright/test'

export const url = 'http://127.0.0.1:46319'
export const button = (p, name) => p.getByRole('button', { name, exact: typeof name === 'string' })
export const phone = { width: 390, height: 844 }
export const common = {
  locale: 'en-IN',
  timezoneId: 'Asia/Kolkata',
  reducedMotion: 'reduce',
  baseURL: url,
}
export const mobile = {
  ...common,
  viewport: phone,
  deviceScaleFactor: 2,
  isMobile: true,
  hasTouch: true,
}

export async function open(page) {
  page.setDefaultTimeout(9000)
  await page.goto('/')
  await button(page, 'Try a sample').first().waitFor()
  await settled(page)
}
export async function settled(page) {
  await page.evaluate(async () => {
    await document.fonts.ready
    await Promise.all([...document.images].map((img) => img.decode()))
    await new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)))
    if (document.documentElement.scrollWidth > window.innerWidth + 1) throw Error('Page overflows')
  })
}

export async function inDemo(run) {
  if (
    await fetch(url).then(
      () => true,
      () => false,
    )
  )
    throw Error('Demo port is occupied')
  const started = performance.now()
  const server = spawn(
    resolve(
      '../backend/target/release/pocketfit-server' + (process.platform === 'win32' ? '.exe' : ''),
    ),
    ['--bind', '127.0.0.1:46319'],
    {
      windowsHide: true,
      stdio: ['ignore', 'ignore', 'inherit'],
      env: {
        ...process.env,
        CI: 'true',
        CLOTHSY_API_KEY: '',
        POCKETFIT_ACCESS_CODE: '',
        POCKETFIT_ADMIN_TOKEN: '',
        POCKETFIT_PUBLIC_ORIGIN: '',
        POCKETFIT_TRYON_MODE: 'mock',
        POCKETFIT_POOL: 'smoke',
        POCKETFIT_STATIC_DIR: resolve('dist'),
      },
    },
  )
  let browser
  try {
    const boot = new Promise((ok, fail) => {
      server.once('spawn', ok)
      server.once('error', fail)
    })
    await boot
    for (let i = 0; i < 500; i++) {
      if (server.exitCode !== null) throw Error('Build the release server first')
      const status = await fetch(url + '/api/health').then(
        (r) => r.json(),
        () => null,
      )
      if (status?.tryon_mode === 'mock') {
        const startupMs = performance.now() - started
        browser = await chromium.launch()
        await run(browser, { startupMs, pid: server.pid })
        return
      }
      await delay(10)
    }
    throw Error('Could not verify mock mode')
  } finally {
    await browser?.close()
    if (server.exitCode === null) server.kill()
  }
}
