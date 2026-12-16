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
    "#container", ".aside", ".aside li", ".command-shortcuts-page", "h2", "p", ".main-block",
    ".el-empty", ".el-alert", ".command-shortcuts-card", ".el-card__header", ".el-card__header strong",
    ".el-card__header [aria-hidden]", ".el-card__body", ".el-card__body .el-scrollbar", ".el-card__footer",
    ".command-shortcuts-command-actions", "code", "button", ".el-dialog", ".el-dialog input",
    ".el-dialog textarea", ".el-form-item__error", ".el-message-box", ".el-message",
  ].join()
  const states = []
  async function shot(state, delay = 405) {
    await wait(delay)
    const name = "original-" + [lang, width, theme, "command-shortcuts", state].join("-")
    const boxes = await js(
      visible(boxSelector) +
        ".map(e=>{const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e);return {name:(e.id.startsWith('el-id-')?'':e.id)||e.className||e.localName,text:e.matches('button,h2,p,strong,code,.el-form-item__error,.el-alert,.el-message-box')?e.innerText.trim().slice(0,80):undefined,x,y,width,height,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,disabled:e.disabled||undefined,selected:e.getAttribute('aria-pressed')??undefined}})",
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
  const save = ".el-dialog__footer .el-button--primary"
  const cancel = ".el-dialog__footer .el-button:first-child"
  const addCommand = ".el-card__footer button.is-link"
  const newFolder = ".command-shortcuts-page > div:first-child button"
  const first = ".el-dialog input"
  const second = ".el-dialog .el-form-item:nth-child(2) input"
  async function saved() {
    await click(save)
    await count(".el-dialog", 0)
  }
  async function required(prefix) {
    await count(".el-dialog")
    await shot(prefix + "-new")
    await click(save)
    await count(".el-form-item__error", 2)
    await shot(prefix + "-required")
  }

  await count(".aside li.active use")
  await count(".el-alert")
  assert.equal(await js("document.querySelector(" + JSON.stringify(newFolder) + ").disabled"), true)
  await shot("load-error")
  await click(".el-alert button")
  await count(".el-empty")
  await shot("empty")
  await click(".el-empty button")
  await required("folder")
  await input(first, "Orchard")
  await input(second, "/Projects/Orchard")
  await saved()
  await count(".command-shortcuts-card")
  await shot("folder")
  await click(".el-card__footer button[aria-label]", 1)
  await shot("folder-edit")
  await js("probe.fail=true")
  await click(save)
  await count(".el-message--error")
  await shot("save-error")
  await js("probe.fail=false")
  await saved()
  await count(".el-message", 0)

  const commands = [
    ["Workspace details", "pwd\ngit status --short"],
    ["Current branch", "git branch --show-current"],
    ["Recent changes", "git log --oneline -5"],
    ["Project files", "ls -la"],
    ["Working directory", "pwd"],
  ]
  for (const [index, [name, content]] of commands.entries()) {
    await click(addCommand)
    if (!index) await required("command")
    await input(first, name)
    await input(".el-dialog textarea", content)
    await saved()
    await count(".command-shortcuts-command-actions", index + 1)
    if (!index) {
      await shot("command")
      await click(".command-shortcuts-command-actions button", 1)
      await shot("command-edit")
      await click(cancel)
      await count(".el-dialog", 0)
    }
  }
  await click(newFolder)
  await input(first, "Atlas")
  await input(second, "/Projects/Atlas")
  await saved()
  await count(".command-shortcuts-folder-drag-handle", 2)
  await count(".command-shortcuts-command-drag-handle", 5)
  await shot("catalog")
  for (const [selector, state] of [
    [".command-shortcuts-command-actions button", "command-delete"],
    [".el-card__footer button[aria-label]", "folder-delete"],
  ]) {
    await click(selector, 2)
    await count(".el-message-box")
    await shot(state)
    await click(".el-message-box__btns button")
    await count(".el-message-box", 0)
  }
  await js("document.querySelector('.el-card__body .el-scrollbar__wrap').scrollTop=999")
  await shot("commands-scrolled")
  await js("document.querySelector('.main-block > .el-scrollbar > .el-scrollbar__wrap').scrollTop=999")
  await shot("folders-scrolled")
  await js("document.querySelector('.main-block > .el-scrollbar > .el-scrollbar__wrap').scrollTop=0")
  await js("document.querySelector('.el-card__body .el-scrollbar__wrap').scrollTop=0")
  const catalog = await js("probe.catalog")
  assert.equal(await js("reverseCommands()"), true)
  await until("document.querySelector('.el-card__body code').textContent.trim() === 'pwd'")
  await shot("commands-reordered")
  assert.equal(await js("reverseFolders()"), true)
  await until("document.querySelector('.el-card__header strong').textContent.trim() === 'Atlas'")
  await shot("folders-reordered")
  const result = await js("probe")
  assert.deepEqual(result.errors, [])
  assert.equal(result.reads, 2)
  assert.equal(result.writes, 10)
  assert.equal(result.failedWrites, 1)
  assert.deepEqual(catalog.folders.map((f) => f.name), ["Orchard", "Atlas"])
  assert.deepEqual(catalog.folders[0].commands.map((c) => [c.description, c.command]), commands)
  assert.deepEqual(result.catalog.folders, [
    catalog.folders[1],
    { ...catalog.folders[0], commands: [...catalog.folders[0].commands].reverse() },
  ])
  fs.appendFileSync(path.join(shots, "receipts.jsonl"),
    JSON.stringify({ lang, theme, width, states, ...result, beforeReorder: catalog }) + "\n")
}
