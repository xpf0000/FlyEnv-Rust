// Same Electron isolation as tests/parity/original-renderer/host.cjs, with
// hardware acceleration enabled so the actual neural scene can initialize.
const { app, BrowserWindow, session } = require("electron")
const fs = require("node:fs"),
  path = require("node:path")
const { pathToFileURL } = require("node:url")
const root = __dirname
for (const key of ["appData", "userData", "sessionData", "logs", "crashDumps"]) {
  const dir = path.join(root, "sandbox-home", key)
  fs.mkdirSync(dir, { recursive: true })
  app.setPath(key, dir)
}
app.setName("FlyEnv Memory Capture")
app.on("window-all-closed", () => {})
const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms))
app
  .whenReady()
  .then(async () => {
    const partition = session.fromPartition("capture")
    const allowed = pathToFileURL(path.join(root, "capture-build")).href + "/"
    partition.setPermissionRequestHandler((_w, _p, cb) => cb(false))
    partition.setPermissionCheckHandler(() => false)
    const rejected = []
    partition.webRequest.onBeforeRequest((details, cb) => {
      const cancel = !details.url.startsWith(allowed) && !details.url.startsWith("data:")
      if (cancel) rejected.push(new URL(details.url).protocol)
      cb({ cancel })
    })
    const shots = path.join(root, "shots")
    fs.mkdirSync(shots)
    for (const [lang, theme, width] of [
      ["en", "light", 1200],
      ["zh", "dark", 900],
    ]) {
      const w = new BrowserWindow({
        show: false,
        width,
        height: 800,
        useContentSize: true,
        frame: false,
        webPreferences: {
          offscreen: true,
          backgroundThrottling: false,
          partition: "capture",
          sandbox: true,
          contextIsolation: true,
          nodeIntegration: false,
        },
      })
      const errors = []
      w.webContents.setWindowOpenHandler(() => ({ action: "deny" }))
      w.webContents.on("will-navigate", (e) => e.preventDefault())
      w.webContents.on("console-message", (e) => {
        if (e.level === "error") {
          errors.push(e.message)
          console.error(e.message.slice(0, 250))
        }
        if (e.level === "warning" && e.message.includes("AI Memory")) console.warn(e.message)
      })
      const js = (expr) => w.webContents.executeJavaScript(expr)
      const until = async (expr) => {
        for (let i = 0; i < 100; i++) {
          if (await js(expr).catch(() => false)) return
          await wait(85)
        }
        throw Error(
          "UI timeout " +
            expr +
            " " +
            (await js("JSON.stringify([document.body.innerText.slice(0,220),window.probe])")),
        )
      }
      await w.loadFile(path.join(root, "capture-build/index.html"), { query: { lang, theme } })
      await require("./captures.cjs")({ w, js, until, wait, shots, width, lang, theme })
      if (errors.length || rejected.length) throw Error(JSON.stringify({ errors, rejected }))
      w.destroy()
    }
    app.exit(0)
  })
  .catch((err) => {
    console.error(err)
    app.exit(1)
  })
