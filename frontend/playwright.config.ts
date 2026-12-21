import { defineConfig } from '@playwright/test'

const baseURL = 'http://127.0.0.1:46317'

export default defineConfig({
  testDir: 'tests',
  timeout: 45000,
  expect: { timeout: 7000 },
  retries: 0,
  workers: 2,
  reporter: 'list',
  use: {
    baseURL,
    locale: 'en-IN',
    screenshot: 'only-on-failure',
    trace: 'off',
    reducedMotion: 'reduce',
  },
  projects: [
    {
      name: 'chromium-390',
      testIgnore: /desktop\.spec/,
      use: {
        browserName: 'chromium',
        viewport: { width: 390, height: 844 },
        hasTouch: true,
        isMobile: true,
      },
    },
    {
      name: 'webkit-360',
      testIgnore: /(accessibility|desktop|touch)\.spec/,
      use: {
        browserName: 'webkit',
        viewport: { width: 360, height: 800 },
        hasTouch: true,
        isMobile: true,
      },
    },
    {
      name: 'firefox-414',
      testIgnore: /(accessibility|desktop|touch)\.spec/,
      use: { browserName: 'firefox', viewport: { width: 414, height: 896 }, hasTouch: true },
    },
    {
      name: 'desktop',
      testIgnore: /touch\.spec/,
      use: { browserName: 'chromium', viewport: { width: 1440, height: 900 } },
    },
  ],
  webServer: {
    command: 'cargo run --locked --release -p pocketfit-server -- --bind 127.0.0.1:46317',
    cwd: '../backend',
    env: {
      POCKETFIT_TRYON_MODE: 'mock',
      POCKETFIT_PUBLIC_ORIGIN: '',
      POCKETFIT_STATIC_DIR: '../frontend/dist',
      CI: 'true',
      CLOTHSY_API_KEY: '',
    },
    url: baseURL + '/api/health',
    timeout: 600000,
    reuseExistingServer: false,
  },
})
