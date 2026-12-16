const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")

module.exports = async ({ w, js, until, wait, shots, width, lang, theme }) => {
  const flag = "opensearch"
  const visible = (s) =>
    "Array.from(document.querySelectorAll(" +
    JSON.stringify(s) +
    ")).filter(el=>el.getClientRects().length && getComputedStyle(el).visibility!=='hidden')"
  const count = (s, n = 1) => until(visible(s) + ".length===" + n)
  const click = async (s, index = 0) => {
    await until(visible(s) + ".length>" + index)
    await js(visible(s) + "[" + index + "].click()")
    await wait(90)
  }
  const input = async (s, value) => {
    await js(
      "(()=>{const e=document.querySelector(" +
        JSON.stringify(s) +
        ");e.focus();e.value=" +
        JSON.stringify(value) +
        ";e.dispatchEvent(new Event('input',{bubbles:true}))})()",
    )
  }
  const boxSelector = [
    "#container",
    ".aside",
    ".aside li",
    ".main-right-panel",
    ".main-block",
    ".module-config",
    ".el-radio-button",
    ".card-header",
    ".el-card",
    ".el-card__header",
    ".el-card__body",
    ".el-card__footer",
    ".el-alert",
    ".el-select",
    ".el-input",
    ".el-input-number",
    ".el-empty",
    ".el-message",
    ".el-message-box",
    ".el-loading-mask",
    ".el-select-dropdown__item",
    ".el-table__row",
    ".el-table-v2__row",
    ".el-drawer",
    ".el-switch",
    ".el-popper",
    ".module-config span.text-xs",
    ".el-input-group__prepend",
    ".el-table th",
    ".el-form-item",
    ".el-form-item__label",
    ".monaco-editor",
    ".tool",
    "button",
  ].join()
  const states = []
  async function shot(state, delay = 405) {
    await wait(delay)
    const name = "original-" + [lang, width, theme, flag, state].join("-")
    const boxes = await js(
      visible(boxSelector) +
        ".map(e=>{const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:(e.id.startsWith('el-id-')?'':e.id)||e.className||e.localName,text:e.matches('button,.el-message,.el-empty,.el-message-box,.el-select-dropdown__item,.el-radio-button,.el-card__header,.el-popper,.el-alert,.el-select,.el-table__row,.el-table-v2__row')?e.innerText.trim().slice(0,80):undefined,x,y,width,height,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,disabled:e.disabled||undefined,selected:e.getAttribute('aria-pressed')??undefined}})",
    )
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0, 2), [width, 800])
    assert.deepEqual(await js("probe.errors"), [])
    const image = await w.webContents.capturePage()
    const png = image.resize({ width, quality: "best" }).toPNG()
    assert.equal(png.readUInt32BE(16), width)
    assert.equal(png.readUInt32BE(20), 800)
    fs.appendFileSync(
      path.join(shots, "layout.jsonl"),
      JSON.stringify({ name, lang, theme, viewport, boxes }) + "\n",
    )
    fs.writeFileSync(path.join(shots, name + ".png"), png)
    states.push(state)
    console.log(lang, state)
  }
  const tabs = ".soft-index-panel > .el-radio-group .el-radio-button"
  const model = (text) => until("models().some(s=>s.includes(" + JSON.stringify(text) + "))")
  const rows = ".el-table__row"
  const dashboard = ".card-header .left button.button"
  const clear = async () => {
    await js("document.querySelectorAll('.el-message__closeBtn').forEach(e=>e.click())")
    await count(".el-message", 0)
  }
  const tab = (i) => click(tabs, i)
  const select = ".el-card__header .el-radio-button"
  const mode = ".tool .el-radio-button"
  const dev = ".module-config .el-switch"
  const tls = ".module-config button.self-start"
  const confirm = ".el-message-box__btns button"
  await count(tabs, 4)
  await count(rows)
  await count(dashboard, 0)
  await shot("service-stopped")
  await js("probe.status(true)")
  await count(dashboard)
  await shot("service-running")
  await js('probe.defer="prepareDashboards"')
  await click(dashboard)
  await count(dashboard + ":disabled")
  const hover = async () => {
    const [x, y] = await js(
      "(()=>{const b=document.querySelector('.card-header .left button.button').getBoundingClientRect();return [Math.round(b.x+b.width/2),Math.round(b.y+b.height/2)]})()",
    )
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await wait(580)
  }
  await hover()
  await shot("dashboard-opening")
  await js('probe.progress("install")')
  await shot("dashboard-installing")
  await js('probe.release("openDashboards")')
  await until("probe.requests.at(-1).method==='openDashboards'")
  await js('probe.progress("start")')
  await shot("dashboard-starting")
  await js("probe.release()")
  await until("probe.external[0]==='http://127.0.0.1:5601'")
  w.webContents.sendInputEvent({ type: "mouseMove", x: 0, y: 0 })
  await js("probe.failBrowser=true")
  await click(dashboard)
  await count(".el-message--error")
  await shot("dashboard-browser-error")
  await clear()
  await js('probe.failBrowser=false; probe.fail="dashboardsDevModeOnly"')
  await click(dashboard)
  await count(".el-message--error")
  await shot("dashboard-dev-required")
  await clear()
  await js("probe.fail='';probe.status(true,true)")
  await count(dashboard, 0)
  await shot("service-busy")
  await js("probe.status(false)")
  await tab(1)
  await count(".version-manager .el-radio-button")
  await count(rows)
  await shot("version-brew")
  await click(".version-manager .left button.button")
  await js("probe.brew.brewFetching=true;probe.brew.brew=[]")
  await count(".el-table__empty-text")
  await shot("version-loading")
  await js("probe.brew.brewFetching=false")
  await shot("version-empty")
  await tab(2)
  await count(select, 3)
  await model("cluster.name: local-search")
  await shot("config-yaml")
  await click(select, 1)
  await count(mode, 0)
  await model("-Xms512m")
  await shot("config-jvm")
  await click(select, 2)
  await model("rootLogger.level")
  await shot("config-log4j")
  await click(select, 0)
  await model("cluster.name: local-search")
  await click(mode, 1)
  await count(dev)
  await count(tls + ":enabled")
  await shot("config-common")
  await js("probe.status(true)")
  await count(tls + ":disabled")
  await shot("config-running")
  await js('probe.defer="applyDevMode"')
  await click(dev)
  await count(dev + ".is-disabled")
  await shot("dev-applying")
  await js("probe.release()")
  await count(".el-message-box")
  await count(dev + ".is-checked")
  await shot("dev-on-restart")
  await click(confirm, 0)
  await count(".el-message-box", 0)
  await clear()
  assert.equal(await js("probe.restarts"), 0)
  // c39c72d Config.vue calls .catch() without a rejection handler.
  // Record that upstream rejection explicitly. No other rejection is accepted.
  assert.deepEqual(await js("probe.errors"), ["cancel"])
  await js("probe.restartCanceled=probe.errors.splice(0)")
  await click(dev)
  await count(".el-message-box")
  await count(".el-message--warning")
  await shot("dev-off-restart")
  await click(confirm, 1)
  await until("probe.restarts===1")
  await count(".el-message-box", 0)
  await clear()
  await js("probe.status(false)")
  await click(".module-config .el-input-group__append button")
  await input(".module-config input.el-input__inner", "")
  await count(tls + ":disabled")
  await shot("tls-incomplete")
  await js("probe.selected='/fixture/rootCA.pem'")
  await click(".module-config .el-input-group__append button")
  await js("probe.selected='/fixture/rootCA-key.pem'")
  await click(".module-config .el-input-group__append button", 1)
  await count(tls + ":enabled")
  await js("probe.fail='tlsCAInvalid'")
  await click(tls)
  await count(".el-message--error")
  await shot("tls-rejected")
  await clear()
  await js("probe.fail='';probe.defer='configureLocalTLS'")
  await click(tls)
  await count(tls + ".is-loading")
  await count(dev + ".is-disabled")
  await js("probe.progress('generate')")
  await shot("tls-generating")
  await js("probe.release()")
  await count(tls, 2)
  await shot("tls-success")
  await clear()
  await js(
    "document.querySelectorAll('.module-config button.self-start')[1].scrollIntoView({block:'end'})",
  )
  await shot("tls-result")
  await click(tls, 1)
  await click(mode, 0)
  // Conf.update() only recomputes disabled. When the file still exists,
  // the raw editor retains the old text until remounted.
  await wait(450)
  await js("probe.beforeRemount=models()[0]")
  assert(!(await js("probe.beforeRemount.includes('plugins.security.ssl.http')")))
  await click(select, 1)
  await model("-Xms512m")
  await click(select, 0)
  await model("plugins.security.ssl.http.enabled: true")
  await js("probe.afterRemount=models()[0]")
  await shot("config-updated")
  await tab(3)
  await model("[localhost] started")
  await shot("log-service")
  await tab(0)
  await until("probe.watchers.length===probe.closed.length")
  await js("probe.dropLog()")
  await tab(3)
  await count(".tool button:disabled", 3)
  await model(lang === "en" ? "No Logs" : "当前无日志")
  await shot("log-empty")
  await tab(0)
  const result = await js("JSON.parse(JSON.stringify(probe))")
  assert.deepEqual(result.errors, [])
  assert.deepEqual(
    result.detached,
    result.requests.map((r, i) => r.method + "-" + i),
  )
  // No current version at mount must select the Homebrew tab without an explicit tab click.
  result.initial = {}
  for (const initial of ["uninstalled", "no-brew"]) {
    await w.loadFile(path.join(__dirname, "capture-build/index.html"), {
      query: { lang, theme, initial },
    })
    await count(".version-manager .el-radio-button")
    await count(initial === "no-brew" ? ".version-manager .app-html-block" : rows)
    await shot("initial-" + initial)
    result.initial[initial] = await js("JSON.parse(JSON.stringify(probe.brew))")
    assert.deepEqual(await js("probe.requests"), [])
  }
  fs.appendFileSync(
    path.join(shots, "receipts.jsonl"),
    JSON.stringify({ lang, theme, width, flag, states, ...result }) + "\n",
  )
}
