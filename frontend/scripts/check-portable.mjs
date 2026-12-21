import { strict as assert } from 'node:assert'
import { chromium } from '@playwright/test'
import { button, mobile, open, settled } from './demo-server.mjs'

// Verify an already running, freshly extracted local demo. Never use a public host.
const baseURL = 'http://127.0.0.1:8000'
const health = await fetch(baseURL + '/api/health')
assert.equal(health.status, 200)
assert.equal((await health.json()).tryon_mode, 'mock')
assert.match(health.headers.get('cache-control'), /no-store/)
for (const file of [
  'pocketfit-target.pdf',
  'notices.txt',
  'manifest.webmanifest',
  'samples/camp-scan.jpg',
  'samples/stripe-scan.jpg',
]) {
  const response = await fetch(baseURL + '/' + file)
  assert.equal(response.status, 200)
  assert.ok((await response.arrayBuffer()).byteLength > 200)
  assert.doesNotMatch(response.headers.get('content-type') || '', /text\/html/)
}
const browser = await chromium.launch()
try {
  const context = await browser.newContext({ ...mobile, baseURL })
  const p = await context.newPage()
  const external = []
  p.on('request', (request) => {
    if (request.url().startsWith('http') && new URL(request.url()).origin !== baseURL)
      external.push('unexpected request')
  })
  p.on('pageerror', (e) => external.push(e.message))
  const tap = (name) => button(p, name).click()
  await open(p)
  await p.evaluate(async () => {
    await navigator.serviceWorker.ready
  })
  await tap('Try a sample')
  await p.waitForURL('**/#edit')
  await tap('Check sample fit')
  await p.getByRole('heading', { name: 'Likely a good fit' }).waitFor()
  await tap(/Eli/)
  await p.getByRole('heading', { name: 'Try a roomier cut' }).waitFor()
  await tap(/Style preview/)
  await tap('Run demo preview')
  await p.getByText(/Demo complete/).waitFor()
  assert.equal(await p.locator('.preview-image').count(), 0)
  await tap('Save to closet')
  await p.getByLabel('Item name').fill('Portable test')
  await tap('Save item')
  await p.waitForURL('**/#closet')
  await context.setOffline(true)
  await p.reload()
  await p.getByText(/Offline ·/).waitFor()
  await p.getByText('Portable test').click()
  await p.getByRole('heading', { name: 'Try a roomier cut' }).waitFor()
  await settled(p)
  await tap('Delete item')
  await p.getByRole('dialog').getByRole('button', { name: 'Delete item' }).click()
  await p.getByText('Save your first find').waitFor()
  await context.setOffline(false)
  await p.reload()
  await p.getByText('Save your first find').waitFor()
  assert.deepEqual(external, [])
  console.log('Passed asset and mock checks, scan, changed verdict, offline reopening and deletion')
  await context.close()
} finally {
  await browser.close()
}
