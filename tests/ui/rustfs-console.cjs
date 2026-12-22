// Use a clean browser context restricted to the console owned by the test instance.
const { chromium } = require("playwright-core")
const url = new URL(process.argv[2])
if (url.hostname !== "127.0.0.1" || url.protocol !== "http:" || !url.port) throw Error("Expected loopback")
;(async () => {
  const browser = await chromium.launch({channel: "chrome", headless: true,
    args: ["--disable-background-networking", "--no-proxy-server"]})
  try {
    const tab = await browser.newPage()
    await tab.route("**/*", route => new URL(route.request().url()).origin === url.origin
      ? route.continue() : route.abort())
    await tab.goto(url.href)
    await tab.locator("input[type=password]").waitFor({timeout: 15000})
    if (!tab.url().startsWith(url.origin + "/rustfs/console/")) throw Error("Unexpected Console route")
    console.log("Console login", tab.url(), await tab.title())
  } finally {
    await browser.close()
  }
})().catch(error => { console.error(error); process.exitCode = 1 })
