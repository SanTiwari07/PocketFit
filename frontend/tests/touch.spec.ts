import { test, expect } from '@playwright/test'
import { begin, button, profile, sample, noOverflow } from './helpers'

test('a native touch drag changes the line, zoom stays usable and Rust rechecks it', async ({
  page,
  context,
}) => {
  await begin(page)
  await sample(page)
  const session = await context.newCDPSession(page)
  const handle = button(page, /Flat chest width point 1/)
  await handle.scrollIntoViewIfNeeded()
  const box = await handle.boundingBox()
  if (!box) throw Error('Missing touch handle')
  const x = box.x + box.width / 2,
    y = box.y + box.height / 2
  const label = button(page, /Edit Flat chest width/)
  const initial = await label.getAttribute('aria-label')
  await session.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x, y }] })
  for (let step = 1; step <= 6; step++) {
    await session.send('Input.dispatchTouchEvent', {
      type: 'touchMove',
      touchPoints: [{ x: x + step * 2, y }],
    })
  }
  await session.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] })
  await expect(label).not.toHaveAttribute('aria-label', initial!)
  await button(page, 'Zoom in').tap()
  await button(page, 'Zoom out').tap()
  await expect(button(page, 'Zoom out')).toBeDisabled()
  await button(page, 'Apply changes').tap()
  await expect(button(page, 'Check sample fit')).toBeEnabled()
  await expect(label).not.toHaveAttribute('aria-label', initial!)
  await noOverflow(page)
})

test('camera captures a synthetic stream, stops tracks and waits for explicit upload', async ({
  page,
}) => {
  await begin(page)
  await profile(page)
  let uploads = 0
  page.on('request', (request) => {
    if (request.url().endsWith('/api/garment/measure')) uploads++
  })
  // Only a local illustration passes through this stream. Never open an actual device.
  await page.evaluate(() => {
    Object.defineProperty(navigator.mediaDevices, 'getUserMedia', {
      value: async () => {
        const image = new Image()
        image.src = '/samples/camp-scan.jpg'
        await image.decode()
        const canvas = document.createElement('canvas')
        canvas.width = image.naturalWidth
        canvas.height = image.naturalHeight
        const stream = canvas.captureStream(15)
        const track = stream.getVideoTracks()[0]
        const stop = track.stop.bind(track)
        track.stop = () => {
          stop()
          document.body.dataset.camera = track.readyState
        }
        const draw = () => {
          canvas.getContext('2d')!.drawImage(image, 0, 0)
          if (track.readyState === 'live') requestAnimationFrame(draw)
        }
        draw()
        return stream
      },
    })
  })
  await page.getByLabel('Scale reference').selectOption('target')
  await button(page, 'Open camera').tap()
  await button(page, 'Capture').tap()
  await expect(page.locator('body')).toHaveAttribute('data-camera', 'ended')
  await expect(button(page, 'Measure garment')).toBeDisabled()
  expect(uploads).toBe(0)
  await page.getByRole('checkbox').check()
  await button(page, 'Measure garment').tap()
  await expect(page).toHaveURL(/#edit$/)
  await expect(button(page, /Edit Flat chest width/)).toBeVisible()
  expect(uploads).toBe(1)
})
