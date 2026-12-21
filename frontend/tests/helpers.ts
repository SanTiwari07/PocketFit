import { expect } from '@playwright/test'
import type { Page } from '@playwright/test'
import { resolve } from 'node:path'

export const button = (p: Page, name: string | RegExp) =>
  p.getByRole('button', { name, exact: typeof name === 'string' })
export const fixture = (name: string) => resolve('../fixtures', name + '.jpg')

export async function begin(page: Page) {
  const health = await (await page.request.get('/api/health')).json()
  expect(health.tryon_mode).toBe('mock')
  await page.goto('/')
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible()
  await page.evaluate(() => document.fonts.ready)
}

export async function noOverflow(page: Page) {
  await page.evaluate(() => document.fonts.ready)
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    ),
  ).toBeLessThanOrEqual(1)
  expect(
    await page.evaluate(
      () => Array.from(document.images).filter((i) => i.complete && !i.naturalWidth).length,
    ),
  ).toBe(0)
}

export async function profile(page: Page, kind: 'body' | 'reference' = 'body') {
  await button(page, 'Scan a garment').click()
  await expect(button(page, 'Save & scan')).toBeVisible()
  if (kind === 'reference') await button(page, 'A favourite top').click()
  await page
    .getByRole('textbox', { name: kind === 'body' ? 'Chest circumference' : 'Flat chest width' })
    .fill(kind === 'body' ? '96' : '53.5')
  await button(page, 'Save & scan').click()
  await expect(page).toHaveURL(/#setup$/)
  await page.getByRole('checkbox').first().check()
  await page.getByRole('checkbox').nth(1).check()
  await button(page, 'Save & scan').click()
  await expect(page).toHaveURL(/#scan$/)
  await expect(page.getByLabel('Scale reference')).toHaveValue('a4')
}
export async function upload(page: Page, name = 'market-top') {
  await page.getByLabel('Scale reference').selectOption('target')
  await page.locator('input[type=file]').setInputFiles(fixture(name))
  await expect(button(page, 'Measure garment')).toBeDisabled()
  await page.getByRole('checkbox').check()
  await button(page, 'Measure garment').click()
  await expect(page).toHaveURL(/#edit$/)
}
export async function sample(page: Page) {
  await button(page, 'Try a sample').click()
  await expect(page).toHaveURL(/#edit$/)
  await expect(button(page, 'Check sample fit')).toBeEnabled()
}
export async function saveItem(page: Page, name: string) {
  await button(page, 'Save to closet').click()
  await page.getByLabel('Item name').fill(name)
  await page.getByLabel('Price or note').fill('Stall 14')
  await button(page, 'Save item').click()
  await expect(page).toHaveURL(/#closet$/)
  await expect(page.getByText(name, { exact: true }).first()).toBeVisible()
}
export async function settings(page: Page) {
  const menu = button(page, 'Open menu')
  if (await menu.isVisible()) {
    await menu.click()
    await page.getByRole('dialog').getByRole('button', { name: 'Settings & privacy' }).click()
  } else await button(page, 'Settings and privacy').click()
}
