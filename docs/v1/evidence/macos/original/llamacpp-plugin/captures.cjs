const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")

module.exports = async ({ w, js, until, wait, shots, width, lang, theme }) => {
  const flag = "llama-cpp"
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
    ".settings-page",
    ".settings-scroll",
    ".settings-form",
    ".settings-grid",
    ".settings-layer-control",
    ".settings-hint",
    ".settings-actions",
    ".el-collapse-item__header",
    ".el-table-v2__row-cell",
    ".el-progress",
    ".el-tag",
    ".el-pagination",
    ".el-textarea",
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
  const confirm = ".el-message-box__btns button"
  const tab = (i) => click(tabs, i)
  const sub = ".el-card__header .el-radio-button"
  const header = ".card-header .left button"
  const vrows = ".el-table-v2__row"
  await count(tabs, 5)
  await count(rows)
  await until("!!manager.selectedModel")
  await shot("service-stopped")
  await js("probe.status(true)")
  await until("manager.launch.state.kind==='running-known'")
  await shot("service-running")
  await click(header, 2)
  await shot("service-endpoint")
  await click(".el-popover .el-select__wrapper")
  await count(".el-select-dropdown__item", 2)
  await shot("service-selector")
  await click(".el-select-dropdown__item", 1)
  await dismiss("service-confirm-switch")
  assert.equal(await js("manager.selectedModel.path"), "Vision-Q4_K_M.gguf")
  await js(
    "document.body.dispatchEvent(new MouseEvent('mousedown',{bubbles:true}));document.body.dispatchEvent(new MouseEvent('mouseup',{bubbles:true}))",
  )
  await js("probe.status(false)")
  async function dismiss(name) {
    await count(confirm, 2)
    await shot(name)
    await click(confirm)
    await count(".el-message-box", 0)
  }
  await tab(1)
  await count(vrows, 2)
  await shot("version-stable")
  await click(vrows + " button", 1)
  await dismiss("version-remove")
  await js('probe.defer="fetchRuntimeVariants"')
  await click(sub, 1)
  await until("!!probe.release")
  await shot("version-loading")
  await js("probe.release()")
  await shot("version-prerelease")
  await tab(2)
  await count(vrows, 4)
  await shot("models-local")
  await click(vrows + " button.el-button--danger")
  await dismiss("models-delete")
  await js("probe.warning=true")
  await click(".card-header .button")
  await count(".el-alert")
  await shot("models-skipped")
  await js("probe.warning=false")
  await click(".card-header .button")
  await count(".el-alert", 0)
  await click(sub, 1)
  await shot("models-hub")
  const expand = ".el-table-v2__expand-icon"
  await js('probe.defer="getHubModelFiles"')
  await click(expand)
  await until("!!probe.release")
  await shot("models-expanding")
  await js("probe.release()")
  await count(vrows, 5)
  await shot("models-files")
  await click(vrows + " button.el-button--primary")
  await count(".el-progress")
  await shot("models-downloading")
  await click(expand)
  await count(vrows, 3)
  await shot("models-pinned")
  await click(vrows + " button[aria-label]")
  await until("manager.modelOperation.status==='cancelled'")
  const search = ".version-manager .el-card__body"
  await input(search + " input", "absent")
  await click(search + " button")
  await count(vrows, 0)
  await shot("models-empty")
  await tab(3)
  await shot("settings-service")
  await input(".settings-page input", "localhost")
  await tab(0)
  await dismiss("settings-unsaved")
  await tab(3)
  assert.equal(await js('document.querySelector(".settings-page input").value'), "127.0.0.1")
  await click(sub, 1)
  await shot("settings-model")
  const position = async (s, i = 0) => {
    await js(visible(s) + "[" + i + "].scrollIntoView({block:'start'})")
    await wait(160)
  }
  await click(".settings-layer-control .el-select__wrapper")
  await shot("settings-layers")
  await click(".settings-layer-control .el-select__wrapper")
  await position(".settings-mode")
  await click(".settings-mode .el-radio-button", 2)
  await count(".settings-file-picker")
  await shot("settings-projector")
  await click(".settings-actions button", 1)
  const collapse = ".settings-page .el-collapse-item__header"
  for (const [i, group] of [
    "performance",
    "chat",
    "speculation",
    "sampling",
    "preview",
  ].entries()) {
    await click(collapse, i)
    await wait(415)
    await position(collapse, i)
    await shot("settings-" + group, 180)
    if (group === "chat") {
      await input("textarea[placeholder='{}']", "[]")
      await position("textarea[placeholder='{}']")
      await count(".text-red-500")
      await shot("settings-invalid-json")
      await input("textarea[placeholder='{}']", "")
    }
    if (group === "preview") {
      await click(".el-collapse .el-radio-button", 1)
      await position(collapse, i)
      await shot("settings-no-launch")
    }
    await click(collapse, i)
    await wait(315)
  }
  await tab(2)
  await click(sub, 0)
  await count(vrows, 4)
  await js(
    visible(vrows) +
      "[2].querySelector('button.el-button.is-link:not(.el-button--danger)').click()",
  )
  await until(
    'document.querySelector(".llamacpp-settings .el-select")?.innerText.includes("Vision-Q8_0")',
  )
  assert.equal(await js("manager.selectedModel.path"), "Vision-Q4_K_M.gguf")
  await position(".settings-page .el-select")
  await shot("settings-other-model")
  await js("probe.replaced=true")
  await tab(2)
  await count(vrows, 4)
  await until("manager.selectedModel?.mtimeMs===2")
  await js(
    visible(vrows) +
      "[0].querySelector('button.el-button.is-link:not(.el-button--danger)').click()",
  )
  await count(".settings-page .el-alert")
  await position(".settings-page .el-select")
  await shot("settings-model-replaced")
  assert.equal(
    await js(
      "manager.settings.modelProfiles[manager.settings.selectedModelKey].fingerprint.mtimeMs",
    ),
    1,
  )
  await tab(4)
  await model("llama_model_loader")
  await shot("logs-stderr")
  await click(sub, 0)
  await model("server listening")
  await shot("logs-stdout")
  await tab(0)
  const result = JSON.parse(await js("JSON.stringify(probe)"))
  await w.loadFile(path.join(__dirname, "capture-build/index.html"), {
    query: { lang, theme, initial: "empty" },
  })
  await count(vrows, 2)
  await shot("initial-uninstalled")
  await tab(2)
  await count(vrows, 0)
  await shot("initial-no-models")
  await tab(3)
  await click(sub, 1)
  await count(".el-empty")
  await shot("initial-no-settings")
  result.initial = JSON.parse(await js("JSON.stringify(probe)"))
  fs.appendFileSync(
    path.join(shots, "receipts.jsonl"),
    JSON.stringify({ flag, lang, width, theme, states, ...result }) + "\n",
  )
}
