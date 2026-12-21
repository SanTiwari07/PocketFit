import { test, expect } from '@playwright/test'
import { begin, button, noOverflow, profile, sample, saveItem, settings } from './helpers'

test('both sample labels agree with the measurements returned by Rust', async ({ page }) => {
  await begin(page)
  for (const name of ['camp', 'stripe']) {
    if (name === 'stripe') await button(page, 'Next sample').click()
    const labels = await page.locator('.stage-dim').allInnerTexts()
    const response = page.waitForResponse((r) => r.url().endsWith('/api/garment/measure'))
    await sample(page)
    const { measurements } = await (await response).json()
    expect(labels[0]).toContain(Number(measurements.chest.toFixed(1)) + ' cm')
    expect(labels[1]).toContain(Number(measurements.length.toFixed(1)) + ' cm')
    await button(page, 'PocketFit home').click()
  }
})

test('small, tablet and desktop layouts keep every page in bounds', async ({ page }) => {
  await begin(page)
  for (const url of ['/', '/#setup', '/#settings', '/#closet']) {
    await page.goto(url)
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible()
    for (const width of [320, 360, 390, 414, 568, 740, 768, 900, 1024, 1366, 1920]) {
      await page.setViewportSize({ width, height: 800 })
      await noOverflow(page)
    }
  }
})

test('clearing storage cancels unsaved views in other tabs', async ({ page, context }) => {
  await begin(page)
  await profile(page)
  await button(page, 'PocketFit home').click()
  await sample(page)
  await button(page, 'Check sample fit').click()
  await saveItem(page, 'Old item')
  const other = await context.newPage()
  await begin(other)
  await other.getByText('Old item').click()
  await expect(other).toHaveURL(/#item\//)
  await settings(page)
  await button(page, 'Clear all PocketFit data').click()
  await button(page, 'Clear all').click()
  await expect(other).toHaveURL(/\/$/)
  await expect(other.getByText('Old item')).toHaveCount(0)
  await button(other, 'Scan a garment').click()
  await expect(other).toHaveURL(/#setup$/)
  await other.reload()
  await expect(button(other, 'Save & scan')).toBeVisible()
})

test('an out-of-date tab cannot save deleted content back to IndexedDB', async ({
  page,
  context,
}) => {
  await begin(page)
  await profile(page)
  const stale = await context.newPage()
  await stale.addInitScript(() =>
    Object.defineProperty(window, 'BroadcastChannel', { value: undefined }),
  )
  await begin(stale)
  await settings(page)
  await button(page, 'Clear all PocketFit data').click()
  await button(page, 'Clear all').click()
  await expect(page).toHaveURL(/\/$/)
  await button(stale, 'My profile').click()
  await button(stale, 'Save profile').click()
  await expect(stale.getByText(/Another tab changed/)).toBeVisible()
  await stale.reload()
  await button(stale, 'Scan a garment').click()
  await expect(stale).toHaveURL(/#setup$/)
})

test('a disabled database permits temporary checks and never claims to have saved', async ({
  page,
}) => {
  await page.addInitScript(() =>
    Object.defineProperty(window, 'indexedDB', {
      value: {
        open() {
          throw new DOMException('Blocked', 'SecurityError')
        },
      },
    }),
  )
  await begin(page)
  await profile(page)
  await expect(page.getByText(/Using a temporary profile/)).toBeVisible()
  await button(page, 'Enter measurements by hand').click()
  await page.getByLabel('Flat chest width').fill('53.5')
  await button(page, 'Check fit').click()
  await button(page, 'Save to closet').click()
  await button(page, 'Save item').click()
  await expect(page.getByText(/Couldn’t save to this browser/)).toBeVisible()
  await page.goto('/')
  await page.reload()
  await button(page, 'Scan a garment').click()
  await expect(page).toHaveURL(/#setup$/)
})

test('changing scale prompts review again and keeps sensitive objects out of instructions', async ({
  page,
}) => {
  await begin(page)
  await profile(page)
  const selector = page.getByLabel('Scale reference')
  await selector.selectOption('card')
  await expect(page.getByText(/Never use a bank card/)).toBeVisible()
  await selector.selectOption('target')
  await expect(page.getByText(/Check both outside edges/)).toBeVisible()
  await page.locator('input[type=file]').setInputFiles('public/samples/camp-scan.jpg')
  await page.getByRole('checkbox').check()
  await selector.selectOption('a4')
  await expect(page.getByRole('checkbox')).not.toBeChecked()
  await expect(button(page, 'Measure garment')).toBeDisabled()
})
