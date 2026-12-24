import { test, expect } from '@playwright/test'
import AxeBuilder from '@axe-core/playwright'
import { begin, button, noOverflow, sample, saveItem } from './helpers'

test('keyboard focus, readable controls, modal dialogs and key screens', async ({ page }) => {
  test.setTimeout(90000)
  const audit = async (label: string) => {
    await noOverflow(page)
    const results = await new AxeBuilder({ page })
      .withTags(['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22aa'])
      .analyze()
    expect
      .soft(
        results.violations.map((v) => ({
          rule: v.id,
          nodes: v.nodes.map((n) => n.target),
          reason: v.nodes[0]?.failureSummary,
        })),
        label,
      )
      .toEqual([])
  }
  await begin(page)
  await audit('Home')
  await button(page, 'Cropped mohair sweater').click()
  await expect(page).toHaveURL(/#look/)
  await audit('Real garment')
  await button(page, 'PocketFit home').click()
  const firstGuide = button(page, 'Measuring guide').first()
  await firstGuide.focus()
  await page.keyboard.press('Enter')
  await expect(page.getByRole('dialog')).toBeVisible()
  await audit('Guide')
  await page.keyboard.press('Escape')
  await expect(firstGuide).toBeFocused()
  await button(page, 'Scan a garment').click()
  await audit('Profile')
  await button(page, 'A favourite top').click()
  await audit('Favourite garment')
  await page.getByRole('textbox', { name: 'Flat chest width' }).fill('52')
  await page.getByRole('checkbox').first().check()
  await page.getByRole('checkbox').last().check()
  await button(page, 'Save & scan').click()
  await audit('Capture')
  await button(page, 'Enter measurements by hand').click()
  await audit('Manual entry')
  await button(page, 'PocketFit home').click()
  await sample(page)
  await audit('Scan editor')
  await button(page, 'Reference').click()
  await audit('Corners')
  await button(page, 'Garment').click()
  await button(page, 'Check sample fit').click()
  await expect(page).toHaveURL(/#result$/)
  await audit('Fit result')
  await saveItem(page, 'Sample shirt')
  await audit('Saved item')
})
