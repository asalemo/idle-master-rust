import { chromium } from 'playwright-core'

// Keep the low-impact setting local to the test browser and its disposable profile.
export async function launchTestBrowser() {
  const quiet = process.env.CODEX_BACKGROUND_RUNNING === '1' ||
    process.env.IDLE_MASTER_LOW_IMPACT === '1'
  if (quiet) console.log('Headless tests requesting software rendering')
  return chromium.launch({
    headless: true,
    channel: process.env.BROWSER_CHANNEL || 'msedge',
    args: quiet
      ? ['--disable-gpu', '--disable-accelerated-2d-canvas', '--disable-accelerated-video-decode']
      : [],
  })
}
