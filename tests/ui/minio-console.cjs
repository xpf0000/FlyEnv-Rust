// Temporary Chromium profile. Credentials arrive over stdin, never argv or test output.
const { chromium } = require("playwright-core")
const [url, user, password] = JSON.parse(require('node:fs').readFileSync(0, "utf8"))
const origin = new URL(url)
if (origin.hostname !== "127.0.0.1" || origin.protocol !== "http:") throw Error("Expected loopback")
;(async () => {
  const browser = await chromium.launch({channel:"chrome", headless:true, args:["--disable-background-networking", "--no-proxy-server"]})
  try {
    const page = await browser.newPage()
    await page.route("**/*", route => new URL(route.request().url()).origin === origin.origin ? route.continue() : route.abort())
    await page.goto(url)
    await page.locator('input[type=password]').waitFor({timeout:10000})
    await page.locator("input:visible").first().fill(user)
    await page.locator('input[type=password]').fill(password)
    const response = page.waitForResponse(r => r.request().method() === 'POST' && r.url().includes('/login'), {timeout:12000})
    await page.locator('input[type=password]').press('Enter')
    if (!(await response).ok()) throw Error("Console refused login")
    await page.waitForURL(/\/(browser|buckets|object-browser)/, {timeout:12000})
    console.log("Chrome logged in at",new URL(page.url()).pathname)
  } finally { await browser.close() }
})().catch(e => { console.error(e.message.split("\n")[0]); process.exitCode = 1 })
