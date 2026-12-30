const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
module.exports = async ({ root, w, js, until, wait }) => {
  const all = ["bun", "deno", "dotnet", "erlang", "flutter", "golang", "gradle", "java",
    "node", "perl", "python", "roadrunner", "ruby", "rust", "swoole-cli", "zig"]
  const capture = async name => {
    await wait(340)
    const boxes = await js(`[...document.querySelectorAll(
      ".menu .active .icon-block,.menu .active .icon-block svg,.soft-index-panel>.el-radio-group>.el-radio-button,.el-card,.el-card__header,.el-table__row,.el-table-v2__row,th.el-table__cell,.version-manager .el-radio-button,.el-table__empty-text"
    )].filter(e=>e.offsetWidth || e instanceof SVGElement).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0]||e.localName,e.innerText?.trim().slice(0,55),x,y,width,height]
    })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const tabs = ".soft-index-panel > .el-radio-group > .el-radio-button"
  const tab = idx => js(`document.querySelectorAll("${tabs}")[${idx}].click()`)
  const mode = process.env.FLYENV_CAPTURE_MODE ?? "quick"
  if (mode === "app-dir") {
    w.setContentSize(1200, 800)
    for (const scenario of ["bun", "bun-env", "node"]) {
      const module = scenario === "bun-env" ? "bun" : scenario
      const query = { module, lang: "zh", theme: "light", elementPlusLocale: "flyenv", appDir: "1", emptyPath: "1" }
      if (scenario === "bun-env") query.desktopPaths = "1"
      await w.loadFile(path.join(root, "capture-build/index.html"), { query })
      await until("document.querySelector('.card-header input')")
      await tab(1)
      await until("document.querySelectorAll('.el-table__row .path').length===" + (module === "bun" ? 3 : 4))
      if (module === "node") {
        await wait(400)
        await js("[...document.querySelectorAll('.path.error')].at(-1).dispatchEvent(new MouseEvent('mouseenter'))")
        await until("[...document.querySelectorAll('.version-error-tips')].some(e=>e.offsetWidth && e.innerText.includes('libsimdjson.34.dylib'))")
      }
      if (scenario === "bun-env") {
        await until("document.querySelectorAll('.el-table__row .path.current').length === 1")
        assert.deepEqual(await js("[...document.querySelectorAll('.el-table__row .path')].map(el=>el.classList.contains('current'))"), [true, false, false])
        await until("document.querySelectorAll('.el-table__row')[1].innerText.includes('旧版备注')")
        await capture("bun-env")
      } else await capture(module === "bun" ? "bun-service" : "node-failed")
    }
    return
  }
  const full = mode.startsWith("full")
  const sizes = full ? [[1200,"en","light"],[800,"zh","dark"],[1480,"zh","light"]] : [[1200,"en","light"]]
  for (const [width,lang,theme] of sizes) {
    w.setContentSize(width, width === 800 ? 600 : 800)
    for (const module of all) {
      const query = { module, lang, theme, elementPlusLocale: "flyenv" }
      if (mode.endsWith("-empty-path")) query.emptyPath = "1"
      await w.loadFile(path.join(root, "capture-build/index.html"), { query })
      await until("document.querySelector('.menu .active .icon-block svg') && document.querySelector('.el-table')")
      const idx = module === "gradle" ? 0 : module === "flutter" ? 2 : 1
      const key = [module, width, lang, theme].join("-")
      if (idx) {
        await until("document.querySelector('.card-header input')")
        await capture(key + "-projects")
        await tab(idx)
      }
      await until("document.querySelectorAll('.el-table__row .path').length===2")
      assert.equal(await js("document.querySelectorAll('th.el-table__cell').length"), 6)
      await capture(key + "-service")
      await tab(idx + 1)
      await until("document.querySelector('.version-manager .el-radio-button')")
      if (!["flutter", "erlang", "python", "perl", "ruby"].includes(module)) {
        await until("document.querySelectorAll('.el-table-v2__row').length===2")
      }
      await capture(key + "-sources")
      if (module === "java") {
        await js("document.querySelectorAll('.version-manager .el-radio-button')[3].click()")
        await until("document.body.innerText.includes('Corretto')")
        await capture(key + "-sdkman")
        await tab(3)
        await until("document.querySelectorAll('.version-manager .el-radio-button').length===5")
        await capture(key + "-maven")
      }
      if (module === "golang") {
        await tab(4)
        await until("document.querySelectorAll('.el-table-v2__row').length===3")
        await capture(key + "-gvm")
        await w.loadFile(path.join(root, "capture-build/index.html"), { query: { ...query, missingGvm: "1" } })
        await until("document.querySelector('.card-header input')")
        await tab(4)
        await until("document.body.innerText.includes('Install GVM?')")
        await capture(key + "-install")
      }
    }
  }
}
