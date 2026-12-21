import { test, expect } from '@playwright/test'
import { begin, button, fixture, noOverflow, sample, saveItem } from './helpers'

test('consent and code gate a preview, stopping and resuming never resubmits', async ({ page }) => {
  const outside: string[] = []
  page.on('request', (request) => {
    if (request.url().startsWith('http') && new URL(request.url()).hostname !== '127.0.0.1')
      outside.push(request.url())
  })
  // Only exercise the state machine. Neither a portrait nor a provider result
  // exists in this test. Intercept requests before the service worker sees them.
  await page.addInitScript(() => {
    const original = window.fetch.bind(window)
    let attempts = 0
    window.fetch = async (input, init) => {
      const path = String(input)
      if (path === '/api/health')
        return Response.json({ status: 'ok', tryon_mode: 'live', access_required: true })
      if (path.startsWith('/api/tryon')) {
        const pending = path === '/api/tryon'
        if (pending) {
          const body = init?.body
          if (!(body instanceof FormData)) throw new Error('Missing request')
          const person = body.get('person'),
            garment = body.get('garment')
          if (
            !(person instanceof File) ||
            !(garment instanceof File) ||
            !person.size ||
            !garment.size ||
            body.get('consent') !== 'true' ||
            body.get('cache') !== 'false' ||
            !body.get('access_code')
          )
            throw new Error('Fields missing')
          document.body.dataset.attempts = String(++attempts)
        }
        return Response.json(
          {
            id: 'test-only',
            mode: 'live',
            image: null,
            status: pending ? 'pending' : 'failed',
            code: pending ? null : 'quota',
            message: pending ? null : 'No preview credits available.',
            timing: { upload_ms: null, provider_ms: null, total_ms: null },
          },
          { status: pending ? 202 : 200 },
        )
      }
      return original(input, init)
    }
  })
  await begin(page)
  await sample(page)
  await button(page, 'Check sample fit').click()
  await button(page, /Style preview/).click()
  const submit = button(page, 'Request live preview')
  await expect(submit).toBeDisabled()
  await expect(page.getByText(/90 days for review/)).toBeVisible()
  await page.locator('.tryon input[type=file]').setInputFiles(fixture('market-top'))
  await expect(page.getByText(/I am the only person/)).toBeVisible()
  await page.locator('.tryon input[type=password]').fill('local-test-input')
  await expect(submit).toBeDisabled()
  await page.getByRole('checkbox', { name: /I am the only person/ }).check()
  await expect(submit).toBeEnabled()
  await submit.click()
  await expect(page.getByText('Waiting for preview')).toBeVisible()
  await button(page, 'Stop waiting').click()
  await expect(page.getByText(/cannot cancel an accepted/)).toBeVisible()
  await button(page, 'Check current request').click()
  await expect(page.getByText('No preview credits available.')).toBeVisible()
  await expect(page.locator('body')).toHaveAttribute('data-attempts', '1')
  await expect(page.locator('.tryon input[type=password]')).toHaveValue('')
  await expect(page.getByRole('checkbox', { name: /I am the only person/ })).not.toBeChecked()
  await expect(page.locator('.preview-image')).toHaveCount(0)
  await saveItem(page, 'Keep this fit')
  expect(outside).toEqual([])
})

test('unavailable previews do not block fit and cannot request a portrait', async ({ page }) => {
  await page.addInitScript(() => {
    const original = window.fetch.bind(window)
    window.fetch = (input, init) =>
      String(input) === '/api/health'
        ? Promise.resolve(
            Response.json({ status: 'ok', tryon_mode: 'unavailable', access_required: false }),
          )
        : original(input, init)
  })
  await begin(page)
  await sample(page)
  await button(page, 'Check sample fit').click()
  await button(page, /Style preview/).click()
  await button(page, 'Check availability').click()
  await expect(page.getByText(/preview service is unavailable/)).toBeVisible()
  await expect(page.locator('.tryon input')).toHaveCount(0)
  await saveItem(page, 'Save without try-on')
})

// Exercise only the display contract. The PocketFit app icon is deliberately
// used as a test image. This path exists only inside the isolated test page.
for (const source of ['live', 'cached'] as const) {
  test(`test-only image demonstrates ${source} labelling and independent saving permission`, async ({
    page,
    context,
    browserName,
  }) => {
    const outbound: string[] = []
    page.on('request', (r) => {
      if (
        r.url().startsWith('http') &&
        (new URL(r.url()).hostname !== '127.0.0.1' || r.url().includes('/api/tryon'))
      )
        outbound.push(new URL(r.url()).pathname)
    })
    await page.addInitScript((mode) => {
      const original = window.fetch.bind(window)
      window.fetch = async (input, init) => {
        if (String(input) === '/api/health')
          return Response.json({ status: 'ok', tryon_mode: 'live', access_required: true })
        if (String(input) === '/api/tryon') {
          const body = init?.body
          if (
            !(body instanceof FormData) ||
            body.get('consent') !== 'true' ||
            body.get('cache') !== 'true'
          )
            throw Error('Consent was missing')
          return Response.json({
            id: 'display-test',
            status: 'success',
            mode,
            image: '/icon-192.png',
            code: null,
            message: null,
            timing: {
              upload_ms: mode === 'cached' ? null : 30,
              provider_ms: mode === 'cached' ? null : 90,
              total_ms: mode === 'cached' ? 1 : 120,
            },
          })
        }
        return original(input, init)
      }
    }, source)
    await begin(page)
    await sample(page)
    await button(page, 'Check sample fit').click()
    await button(page, /Style preview/).click()
    await page.locator('.tryon input[type=file]').setInputFiles(fixture('market-top'))
    await page.locator('.tryon input[type=password]').fill('display-test')
    await page.getByRole('checkbox', { name: /I am the only person/ }).check()
    await page.getByRole('checkbox', { name: /Allow this session/ }).check()
    await button(page, 'Request live preview').click()
    const header = page.locator('.preview-image figcaption')
    await expect(header).toContainText(
      source === 'cached' ? 'Reused from this session' : 'Live preview',
    )
    await expect(header).toContainText('AI-generated by Clothsy')
    await page.getByText('Fit guidance', { exact: true }).click()
    const zones = page.locator('.guidance-zones')
    await expect(zones).toBeVisible()
    await expect(zones).toContainText('Chest room')
    await expect(zones).toContainText('In range')
    await expect(zones).toContainText('No comparison')
    await page.getByText('Preview timing', { exact: true }).click()
    await expect(page.locator('.tryon dd').last()).toHaveText(/^\d+ ms$/)
    await expect(page.locator('.tryon .numbers dd').nth(2)).toHaveText(
      source === 'cached' ? '—' : '90 ms',
    )
    await noOverflow(page)
    await button(page, 'Save to closet').click()
    const keep = page.getByRole('checkbox', { name: /Keep the generated portrait/ })
    await expect(keep).not.toBeChecked()
    if (source === 'cached') await keep.check()
    await page.getByLabel('Item name').fill('Storage test')
    await button(page, 'Save item').click()
    await page.waitForURL('**/#closet')
    if (browserName === 'chromium') {
      await page.evaluate(() => navigator.serviceWorker.ready.then(() => true))
      await context.setOffline(true)
    }
    await page.reload()
    await page.getByText('Storage test').click()
    await expect(page.getByRole('heading', { name: 'Likely a good fit' })).toBeVisible()
    if (source === 'cached') {
      await expect(header).toContainText('Saved on this device')
      await expect(page.locator('.preview-image img')).toHaveAttribute(
        'src',
        /^data:image\/png;base64,/,
      )
      await page.getByText('Fit guidance', { exact: true }).click()
      await expect(zones).toContainText('Chest room')
    } else await expect(page.locator('.preview-image')).toHaveCount(0)
    await context.setOffline(false)
    expect(outbound).toEqual([])
  })
}
