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
    Object.defineProperty(window.DeviceOrientationEvent, 'requestPermission', {
      value: async () => 'granted',
    })
    Object.defineProperty(navigator.mediaDevices, 'getUserMedia', {
      value: async (options: MediaStreamConstraints) => {
        if (options.audio !== false) throw Error('Do not request audio')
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
  await expect(button(page, 'Capture')).toBeEnabled()
  await button(page, 'Enable level').tap()
  await expect(page.getByText('Reading level…')).toBeVisible()
  await page.evaluate(() => {
    window.dispatchEvent(new DeviceOrientationEvent('deviceorientation', { beta: 9, gamma: 0 }))
  })
  await expect(page.getByText(/9° · Straighten the phone/)).toBeVisible()
  await page.evaluate(() => {
    window.dispatchEvent(new DeviceOrientationEvent('deviceorientation', { beta: 2, gamma: 0 }))
  })
  await expect(page.getByText(/2° · Nearly level/)).toBeVisible()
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

test('a hidden camera and a failed player both release their tracks without uploading', async ({
  page,
}) => {
  await begin(page)
  await profile(page)
  let uploads = 0
  page.on('request', (r) => {
    if (r.url().includes('/api/garment')) uploads++
  })
  await page.evaluate(() => {
    let count = 0
    Object.defineProperty(navigator.mediaDevices, 'getUserMedia', {
      value: async () => {
        const c = document.createElement('canvas')
        c.width = 320
        c.height = 240
        const stream = c.captureStream(8)
        const track = stream.getVideoTracks()[0]
        const stop = track.stop.bind(track)
        track.stop = () => {
          stop()
          document.body.dataset.released = String(++count)
        }
        const draw = () => {
          c.getContext('2d')!.fillRect(0, 0, c.width, c.height)
          if (track.readyState === 'live') requestAnimationFrame(draw)
        }
        draw()
        return stream
      },
    })
    Object.defineProperty(window.DeviceOrientationEvent, 'requestPermission', {
      value: async () => 'denied',
    })
  })
  await button(page, 'Open camera').tap()
  await expect(button(page, 'Capture')).toBeEnabled()
  await button(page, 'Enable level').tap()
  await expect(page.getByText(/Level permission denied/)).toBeVisible()
  await expect(button(page, 'Capture')).toBeEnabled()
  await page.evaluate(() => {
    Object.defineProperty(document, 'hidden', { configurable: true, value: true })
    document.dispatchEvent(new Event('visibilitychange'))
    Reflect.deleteProperty(document, 'hidden')
  })
  await expect(page.locator('body')).toHaveAttribute('data-released', '1')
  await expect(page.getByRole('alert')).toContainText('Camera stopped')
  await button(page, 'Back to photo options').tap()
  await page.evaluate(() => {
    HTMLMediaElement.prototype.play = async () => {
      throw Error('Player unavailable')
    }
  })
  await button(page, 'Open camera').tap()
  await expect(page.getByRole('alert')).toContainText('Camera unavailable')
  await expect(page.locator('body')).toHaveAttribute('data-released', '2')
  await button(page, 'Back to photo options').tap()
  await expect(button(page, 'Upload photo')).toBeEnabled()
  expect(uploads).toBe(0)
})

test('closing a pending permission dialog discards a late stream', async ({ page }) => {
  await begin(page)
  await profile(page)
  await page.evaluate(() => {
    Object.defineProperty(navigator.mediaDevices, 'getUserMedia', {
      value: async () => {
        document.body.dataset.camera = 'waiting'
        await new Promise<void>((ok) =>
          window.addEventListener('test-grant', () => ok(), { once: true }),
        )
        const c = document.createElement('canvas')
        const stream = c.captureStream(1)
        const track = stream.getVideoTracks()[0]
        const stop = track.stop.bind(track)
        track.stop = () => {
          stop()
          document.body.dataset.camera = track.readyState
        }
        return stream
      },
    })
  })
  await button(page, 'Open camera').tap()
  await expect(page.locator('body')).toHaveAttribute('data-camera', 'waiting')
  await button(page, 'Close').tap()
  await page.evaluate(() => window.dispatchEvent(new Event('test-grant')))
  await expect(page.locator('body')).toHaveAttribute('data-camera', 'ended')
  await expect(page.locator('video')).toHaveCount(0)
  await expect(button(page, 'Upload photo')).toBeVisible()
})
