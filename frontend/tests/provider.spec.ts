import { test, expect } from '@playwright/test'
import { begin, button, fixture, sample, saveItem } from './helpers'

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
