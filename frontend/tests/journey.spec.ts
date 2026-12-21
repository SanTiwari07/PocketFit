import { test, expect } from '@playwright/test'
import {
  begin,
  button,
  fixture,
  noOverflow,
  profile,
  sample,
  saveItem,
  settings,
  upload,
} from './helpers'

test.beforeEach(async ({ page }) => {
  page.on('pageerror', (err) => {
    throw err
  })
  await begin(page)
})

test('first visit, consent, manual entry, offline closet, deletion', async ({
  page,
  context,
  browserName,
}) => {
  const seen: string[] = []
  page.on('request', (req) => {
    if (req.url().includes('/api/')) seen.push(new URL(req.url()).pathname)
  })
  await profile(page)
  await noOverflow(page)
  await button(page, 'Enter measurements by hand').click()
  await page.getByLabel('Flat chest width').fill('53.5')
  await page.getByLabel('Shoulder width').fill('43')
  await page.getByLabel('Body length').fill('67')
  await button(page, 'No').click()
  await button(page, 'in').click()
  await expect(page.getByLabel('Flat chest width')).toHaveValue('21.1')
  await button(page, 'cm').click()
  await expect(page.getByLabel('Flat chest width')).toHaveValue('53.5')
  await button(page, 'Check fit').click()
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Likely a good fit')
  await expect(page.getByText('107 cm vs 96 cm')).toBeVisible()
  await noOverflow(page)
  await saveItem(page, 'Cotton top')
  expect(seen.some((path) => path.includes('garment') || path.includes('tryon'))).toBe(false)
  await page.reload()
  if (browserName === 'chromium') {
    await page.evaluate(() => navigator.serviceWorker.ready.then(() => true))
    await context.setOffline(true)
    await page.reload()
    await expect(page.getByText(/Offline ·/)).toBeVisible()
  }
  await page.getByText('Cotton top').click()
  await expect(page.getByText('107 cm vs 96 cm')).toBeVisible()
  await button(page, 'Delete item').click()
  await page.getByRole('dialog').getByRole('button', { name: 'Delete item' }).click()
  await expect(page.getByText('Save your first find')).toBeVisible()
  await context.setOffline(false)
  await settings(page)
  await button(page, 'Clear all PocketFit data').click()
  await button(page, 'Clear all').click()
  await expect(page).toHaveURL(/\/$/)
  await page.reload()
  await button(page, 'Scan a garment').click()
  await expect(page).toHaveURL(/#setup$/)
})

test('sample UI, confidence, independent profile switches, demo preview and comparison', async ({
  page,
}) => {
  const preview: string[] = []
  page.on('request', (req) => {
    if (req.method() === 'POST' && req.url().endsWith('/api/tryon'))
      preview.push(req.postData() ?? '')
  })
  await sample(page)
  const labels = await page
    .locator('.line-tag')
    .evaluateAll((elements) => elements.map((el) => el.getBoundingClientRect().toJSON()))
  expect(labels).toHaveLength(4)
  for (const [i, a] of labels.entries())
    for (const b of labels.slice(i + 1)) {
      expect(
        a.left >= b.right || a.right <= b.left || a.top >= b.bottom || a.bottom <= b.top,
      ).toBeTruthy()
    }
  await noOverflow(page)
  await button(page, 'Check sample fit').click()
  await expect(page).toHaveURL(/#result$/)
  await expect(page.getByText(/Fictional profiles/)).toBeVisible()
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Likely a good fit')
  await button(page, /Eli/).click()
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Try a roomier cut')
  await button(page, /June/).click()
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Check the measurements')
  expect(preview).toHaveLength(0)
  await button(page, /Style preview/).click()
  await button(page, 'Run demo preview').click()
  await expect(page.getByText(/Demo complete/)).toBeVisible()
  expect(preview).toHaveLength(1)
  expect(preview[0]).not.toContain('name="person"')
  await expect(page.locator('.preview-image')).toHaveCount(0)
  await button(page, 'Next sample').click()
  await expect(page.getByRole('heading', { name: 'Breton tee' })).toBeVisible()
  await button(page, 'Check sample fit').click()
  await saveItem(page, 'Stripe')
  await button(page, 'PocketFit home').click()
  await sample(page)
  await button(page, 'Check sample fit').click()
  await saveItem(page, 'Camp')
  await button(page, 'Compare').click()
  await expect(page.getByRole('table')).toBeVisible()
  const first = await page.getByLabel('First saved item').inputValue()
  await button(page, 'Swap sides').click()
  await expect(page.getByLabel('Second saved item')).toHaveValue(first)
  await noOverflow(page)
  await page.reload()
  await expect(page.getByRole('table')).toBeVisible()
})

test('upload, correct, review, override and persist a comparison without photos', async ({
  page,
}) => {
  await profile(page, 'reference')
  await upload(page)
  await expect(page.getByRole('button', { name: /Edit Flat chest width, 5/ })).toBeVisible()
  await expect(button(page, 'Check fit')).toBeDisabled()
  const handle = button(page, /Flat chest width point 1/)
  await handle.focus()
  await page.keyboard.press('Shift+ArrowRight')
  await button(page, 'Zoom in').click()
  await button(page, 'Nudge right').click()
  await button(page, 'Zoom out').click()
  await button(page, 'Apply changes').click()
  await expect(button(page, 'Check fit')).toBeVisible()
  await page.getByRole('textbox', { name: 'Flat chest width' }).fill('53.5')
  await expect(page.getByText('Tape override')).toBeVisible()
  await page.getByRole('checkbox').check()
  await button(page, 'Check fit').click()
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Likely a good fit')
  await expect(page.getByText('53.5 cm vs 53.5 cm')).toBeVisible()
  await saveItem(page, 'Top by the window')
  await expect(page.locator('img.thumb')).toHaveCount(0)
  await settings(page)
  await button(page, 'Remove profile').click()
  await page.getByRole('dialog').getByRole('button', { name: 'Remove profile' }).click()
  await expect(button(page, 'Set up')).toBeVisible()
  await button(page, 'Open closet').click()
  await expect(page.getByText('Top by the window')).toBeVisible()
})

test('missing reference, invalid geometry and manual recovery', async ({ page }) => {
  await profile(page)
  await upload(page, 'no-target')
  await expect(page.getByText(/Mark the four corners/)).toBeVisible()
  await button(page, 'Tap four corners').click()
  const img = page.locator('.place-target')
  for (const x of [11, 35, 65, 85]) await img.click({ position: { x, y: 23 } })
  await button(page, 'Apply changes').click()
  await expect(page.getByRole('alert')).toBeVisible()
  await button(page, 'Start over with tape readings').click()
  await page.getByLabel('Flat chest width').fill('44')
  await button(page, 'Check fit').click()
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Try a roomier cut')
})

test('denied camera, invalid image, crop, cancel and network error never use try-on', async ({
  page,
}) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'mediaDevices', {
      configurable: true,
      value: {
        getUserMedia: async () => {
          throw new DOMException('Denied', 'NotAllowedError')
        },
      },
    })
  })
  await profile(page)
  await page.reload()
  await button(page, 'Open camera').click()
  await expect(page.getByRole('alert')).toContainText(/permission was denied/)
  await button(page, 'Back to photo options').click()
  const input = page.locator('input[type=file]')
  await input.setInputFiles({
    name: 'invalid.jpg',
    mimeType: 'image/jpeg',
    buffer: Buffer.from('invalid image'),
  })
  await expect(page.getByRole('alert')).toContainText(/read this photo/)
  await input.setInputFiles(fixture('market-top'))
  await button(page, 'Crop').click()
  await button(page, /Crop corner 1/).press('ArrowRight')
  await button(page, 'Apply crop').click()
  await expect(button(page, 'Measure garment')).toBeDisabled()
  await page.getByRole('checkbox').check()
  await page.getByLabel('Scale reference').selectOption('target')
  await expect(button(page, 'Measure garment')).toBeDisabled()
  await page.getByRole('checkbox').check()
  // Inject the fault at fetch so a service worker cannot bypass request interception.
  await page.evaluate(() => {
    const fetch = window.fetch.bind(window)
    window.fetch = (url, init) =>
      String(url) === '/api/garment/measure'
        ? Promise.reject(new TypeError('Offline test'))
        : fetch(url, init)
  })
  await button(page, 'Measure garment').click()
  await expect(page.getByRole('alert')).toContainText('reach PocketFit')
  await button(page, 'Retake or replace').click()
  await expect(button(page, 'Upload photo')).toBeVisible()
})
