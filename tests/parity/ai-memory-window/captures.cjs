const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")

module.exports = async ({ w, js, until, wait, shots, width, lang, theme }) => {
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
  const input = async (s, value, enter = false) => {
    await js(
      "(()=>{const e=document.querySelector(" +
        JSON.stringify(s) +
        ");e.focus();e.value=" +
        JSON.stringify(value) +
        ";e.dispatchEvent(new Event('input',{bubbles:true}))})()",
    )
    if (enter)
      await js(
        "document.querySelector(" +
          JSON.stringify(s) +
          ").dispatchEvent(new KeyboardEvent('keyup',{key:'Enter',code:'Enter',bubbles:true}))",
      )
  }
  const scroll = (s) =>
    js("document.querySelector(" + JSON.stringify(s) + ").scrollIntoView({block:'center'})")
  const tab = (i) => click(".memory-navigation .el-radio-button", i)
  const hits = (n) =>
    until(
      "document.querySelector('.universe-legend button small')?.textContent.trim()==='" + n + "'",
    )
  const settle = () => until("window.probe && !probe.listeners.length")
  const boxSelector = [
    "#container",
    ".aside",
    "[data-module=ai-memory]",
    ".memory-page",
    ".memory-navigation",
    ".memory-navigation .el-radio-button",
    ".main-block",
    ".memory-toolbar",
    ".memory-toolbar>*",
    ".universe-heading",
    ".universe-controls",
    ".universe-canvas-wrap",
    ".universe-legend",
    ".universe-legend button",
    ".universe-empty-caption",
    ".universe-unavailable",
    ".show-browser .memory-browser",
    ".show-browser .memory-item",
    "#memory-detail",
    ".memory-detail-actions button",
    ".el-dialog",
    ".el-dialog input",
    ".el-dialog textarea",
    ".el-dialog button",
    ".el-popconfirm",
    ".el-select-dropdown__item",
    ".project-path-row",
    ".connection-panel",
    ".client-option",
    ".generic-snippet",
    ".maintenance-actions",
    ".maintenance-check",
    ".maintenance-storage",
    ".memory-calls-table",
    ".memory-call-detail",
  ].join()
  const states = []
  async function shot(state, delay = 405) {
    await settle()
    await wait(delay)
    const name = "original-" + [lang, width, theme, "ai-memory", state].join("-")
    const boxes = await js(
      visible(boxSelector) +
        ".map(e=>{const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:(e.id.startsWith('el-id-')?'':e.id)||e.className||e.localName,text:e.matches('.el-radio-button,button,.client-option,.universe-heading,.memory-item,.el-select-dropdown__item')?e.innerText.trim().slice(0,80):undefined,x,y,width,height,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,disabled:e.disabled||undefined,selected:e.getAttribute('aria-pressed')??undefined}})",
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
  await count("#memory-search")
  await count(".memory-navigation .el-radio-button", 4)
  await count("[data-module=ai-memory].active .icon-block.run use")
  await count("[data-module=ai-memory] .el-switch", 0)
  await count(".universe-canvas-wrap canvas[role=img]")
  await count(".universe-empty-caption")
  await shot("empty", 850)
  // Same private editor validation and unknown-write retry as the original
  // test/fixtures/ai-memory-app-smoke-host.ts. Current views have no list tab.
  await click("#memory-new")
  await count("#memory-save")
  await shot("new")
  await click("#memory-save")
  await count("#memory-validation")
  await shot("required")
  await input("#memory-title", "First manual memory")
  await input("#memory-summary", "Saved from the actual form")
  await input("#memory-content", "A complete user-created memory")
  await click("#memory-save")
  await count(".el-dialog #memory-operation")
  assert.equal(await js("document.querySelector('#memory-save').disabled"), true)
  await scroll("#memory-operation")
  await shot("uncertain")
  await click(".el-dialog #memory-operation button")
  await until("probe.write==='replayed'")
  await count(".el-dialog", 0)
  await hits(25)
  await count(".el-message", 0)
  await shot("universe", 950)
  await click(".browser-toggle")
  await count(".show-browser .browser-overview")
  await shot("overview")
  await click(".universe-legend button", 1)
  await count(".show-browser .memory-item", 3)
  await shot("category", 840)
  await click(".memory-item")
  await count("#memory-edit")
  await shot("detail", 840)
  await click("#memory-edit")
  await count("#memory-reason")
  await shot("edit")
  await click(".el-dialog .el-collapse-item__header")
  await wait(350)
  await scroll(".memory-editor-grid")
  await shot("advanced")
  await click(".el-dialog__headerbtn")
  await count(".el-dialog", 0)
  await click(".memory-detail-actions button", 1)
  await count("#memory-archive-save")
  await click("#memory-archive-save")
  await count(".el-dialog .el-form-item__error")
  await shot("archive")
  await click(".el-dialog__headerbtn")
  await count(".el-dialog", 0)
  await click("#memory-delete")
  await count(".el-popconfirm")
  await shot("delete")
  await click(".el-popconfirm button")
  await count(".el-popconfirm", 0)
  await click("#memory-detail > header button")
  await click(".universe-legend button")
  await input("#memory-query", "Release", true)
  await hits(3)
  await shot("query")
  await input("#memory-query", "", true)
  await hits(25)
  await click(".memory-toolbar .el-select__wrapper")
  await count(".el-select-dropdown__item", 4)
  await shot("scopes")
  await click(".memory-project-option", 0)
  await hits(5)
  await count(".memory-project-action", 2)
  await shot("project")
  await click(".memory-toolbar .el-select__wrapper")
  await click(".memory-project-option", 1)
  await count(".universe-notices .el-alert--warning")
  await shot("project-missing")
  await click(".memory-toolbar .el-select__wrapper")
  await click(".el-select-dropdown__item", 3)
  await count("#memory-project-path")
  await shot("choose-project")
  await input("#memory-project-path", "/Projects/Orchard/tools", true)
  await count(".memory-project-notice .el-checkbox")
  await shot("project-candidate")
  await click(".memory-toolbar .el-select__wrapper")
  await click(".el-select-dropdown__item", 0)
  await hits(25)
  await click(".universe-controls button", 1)
  await until(
    "document.querySelectorAll('.universe-controls button')[1].getAttribute('aria-pressed')==='true'",
  )
  await shot("reduced-motion")
  await js(
    "document.querySelector('.universe-canvas-wrap canvas').getContext('webgl2').getExtension('WEBGL_lose_context').loseContext()",
  )
  await count(".universe-unavailable")
  await shot("webgl-lost")
  await click(".universe-unavailable button")
  await count(".universe-canvas-wrap canvas")
  await count(".universe-unavailable", 0)
  await tab(1)
  await count(".client-option", 7)
  await shot("connect")
  await click(".generic-option")
  await until("document.querySelector('.generic-snippet')?.textContent.includes('127.0.0.1')")
  await scroll(".generic-snippet")
  await shot("http")
  await click(".transport-tabs button", 1)
  await until(
    "document.querySelector('.generic-snippet')?.textContent.includes('flyenv-mcp-stdio.mjs')",
  )
  await scroll(".generic-snippet")
  await shot("stdio")
  await click(".page-bottom details summary")
  await scroll("#memory-connect-project")
  await shot("connect-project")
  await tab(2)
  await count(".maintenance-details")
  await count(".project-path-row")
  await shot("maintenance")
  await click(".project-paths-heading button")
  await count(".project-path-row", 2)
  await click(".maintenance-details summary")
  await scroll(".maintenance-storage")
  await shot("maintenance-details")
  await tab(3)
  await count(".memory-calls-empty")
  await shot("calls-empty")
  await js("probe.calls=true")
  await click(".memory-calls-refresh")
  await count(".memory-calls .el-table__row", 3)
  await shot("calls")
  await click(".memory-calls .el-table__expand-icon")
  await count(".memory-call-detail")
  await shot("call-detail")
  await tab(1)
  await count(".generic-content")
  await tab(0)
  await count(".universe-canvas-wrap canvas")
  await hits(25)
  await js("probe.mode='partial'")
  await click("#memory-refresh")
  await count(".universe-notices .el-alert--warning")
  await hits(25)
  await shot("refresh-partial")
  await js("probe.mode='error'")
  await click("#memory-refresh")
  await count(".universe-notices .el-alert--error")
  await shot("refresh-error")
  await js("probe.mode='records'")
  await click("#memory-refresh")
  await hits(25)
  await settle()
  const receipt = await js(
    "({requests:probe.requests,listeners:probe.listeners,errors:probe.errors,write:probe.write})",
  )
  assert.deepEqual(receipt.listeners, [])
  assert.deepEqual(receipt.errors, [])
  assert.equal(receipt.write, "replayed")
  fs.appendFileSync(
    path.join(shots, "receipts.jsonl"),
    JSON.stringify({ lang, width, theme, states, ...receipt }) + "\n",
  )
}
