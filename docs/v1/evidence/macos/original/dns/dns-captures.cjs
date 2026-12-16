const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const invoke = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const tabs = ".soft-index-panel > .el-radio-group .el-radio-button"
  const mode = ".module-config .tool .el-radio-button"
  const click = (selector, i = 0) => invoke((sel, at) => document.querySelectorAll(sel)[at].dispatchEvent(new MouseEvent("click", { bubbles:true })), selector, i)
  const labels = sel => invoke(s => [...document.querySelectorAll(s)].filter(e => e.offsetWidth).map(e => e.innerText.trim()), sel)
  const selectors = [".aside", ".aside li", ".soft-index-panel", tabs, ".dns-panel", ".top-tab", ".top-tab .el-select",
    ".top-tab .ip", ".top-tab svg", ".dns-panel .el-card", ".table-header", ".status svg", ".table-header button",
    ".el-table-v2__header-cell", ".el-table-v2__row-cell", ".el-empty", ".module-config",
    ".module-config .el-card", ".module-config .el-select", ".module-config .tool", ".monaco-editor"]
  const shot = async (prefix, state) => {
    await wait(400)
    const boxes = await invoke(list => Object.fromEntries(list.map(selector => [selector,
      [...document.querySelectorAll(selector)].filter(el => el.getClientRects().length).map(el => {
        const { x, y, width, height } = el.getBoundingClientRect()
        const { color, fontSize } = getComputedStyle(el)
        return [x, y, width, height, color, fontSize]
      }),
    ]).filter(([, boxes]) => boxes.length > 0)), selectors)
    console.log("DNS_LAYOUT " + JSON.stringify({ prefix, state, boxes }))
    const png = (await w.webContents.capturePage()).toPNG()
    fs.writeFileSync(path.join(root, "original-" + prefix + "-" + state + ".png"), png)
  }
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-" + width + "-" + theme
    w.setContentSize(width, 800)
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module: "dns", lang, theme, elementPlusLocale: "flyenv" } })
    await until("document.querySelector('.top-tab .el-select')?.innerText.includes('192.168.1.20')")
    assert.deepEqual(await labels(tabs), lang === "en" ? ["Service","Configuration"] : ["服务","配置文件"])
    await shot(prefix, "idle")
    await click(".top-tab .el-select__wrapper")
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
    assert.deepEqual(await labels(".el-select-dropdown__item"), ["192.168.1.20", "10.0.0.3"])
    await click(".el-select-dropdown__item", 1)
    await until("document.querySelector('.top-tab .el-select')?.innerText.includes('10.0.0.3')")
    assert.equal(await js("window.currentConfig"), undefined)
    await click(".table-header .status svg")
    await until("!!document.querySelector('.top-tab.running')")
    await js("window.emitAnswers()")
    await until("document.body.innerText.includes('shop.test')")
    assert.deepEqual((await labels(".el-table-v2__row-cell")).slice(0, 3), ["shop.test", "192.168.1.20", "60"])
    await shot(prefix, "running")
    await click(".table-header .status.refresh svg")
    await until("!!document.querySelector('.top-tab.running')")
    await click(".table-header button")
    await until("!document.body.innerText.includes('shop.test')")
    await click(".table-header .status.running svg")
    await until("!document.querySelector('.top-tab.running')")
    await click(tabs, 1)
    if (lang === "zh") {
      // ConfStore remembers the last selected mode across page reloads.
      await until("document.querySelector('.module-config .el-select')?.innerText.includes('0.0.0.0')")
      await click(mode, 0)
    }
    await until("window.visibleEditorValues()[0]?.includes('phpmyadmin.test')")
    await shot(prefix, "config")
    await click(mode, 1)
    await until("document.querySelector('.module-config .el-select')?.innerText.includes('0.0.0.0')")
    await shot(prefix, "common")
    await click(".module-config .el-select__wrapper")
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
    assert.deepEqual(await labels(".el-select-dropdown__item"), ["0.0.0.0", "192.168.1.20", "10.0.0.3"])
    await shot(prefix, "bind")
    await click(".el-select-dropdown__item", 1)
    await wait(700)
    await until("document.querySelector('.module-config .el-badge__content.is-dot')?.offsetWidth")
    await click(".module-config .tool button", 1)
    await until("window.currentConfig && JSON.parse(window.currentConfig).bind === '192.168.1.20'")
    await click(tabs)
    await until("document.querySelector('.top-tab .ip')?.innerText.includes('192.168.1.20')")
    await shot(prefix, "fixed")
    console.log("DNS_PASS " + prefix)
  }
}
