const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const invoke = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const file = path.join(root, "capture-build/index.html")
  const tabs = ".soft-index-panel > .el-radio-group .el-radio-button"
  const sources = ".version-manager .el-radio-button"
  const lead = ".card-header, .el-table__header th, .el-table__row, .el-table__empty-text"
  const selected = tabs + ".is-active"
  const defaultBoxes = "#container, .aside, .aside li, .aside .el-switch, .soft-index-panel, " + tabs + ", .main-block, "
  const measure = (selectors) => invoke(list => {
    return Object.fromEntries(list.map(selector => {
      const nodes = [...document.querySelectorAll(selector)].filter(e => e.offsetWidth && e.offsetHeight)
      return [selector, nodes.map(el => {
        const rect = el.getBoundingClientRect()
        const style = getComputedStyle(el)
        return { text: el.innerText.trim().slice(0, 130), x: rect.x, y: rect.y, width: rect.width,
          height: rect.height, color: style.color, background: style.backgroundColor, font: style.fontSize,
          weight: style.fontWeight, visible: rect.bottom > 0 && rect.top < innerHeight && rect.left < innerWidth }
      })]
    }))
  }, selectors.split(", "))
  const labels = selector => invoke(sel => [...document.querySelectorAll(sel)]
    .filter(e => e.offsetWidth && e.offsetHeight).map(e => e.innerText.trim()), selector)
  const click = (selector, at = 0) => invoke((s, i) => document.querySelectorAll(s)[i].click(), selector, at)
  const shot = async (prefix, state, selectors) => {
    await wait(320)
    const record = {
      prefix, state,
      viewport: await js("[innerWidth, innerHeight, devicePixelRatio]"),
      tableScrollWidth: await js("document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap')?.scrollWidth ?? null"),
      boxes: await measure(defaultBoxes + selectors),
    }
    console.log("MKCERT_LAYOUT " + JSON.stringify(record))
    const png = (await w.webContents.capturePage()).toPNG()
    fs.writeFileSync(path.join(root, "original-" + prefix + "-" + state + ".png"), png)
  }
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-" + width + "-" + theme
    w.setContentSize(width, 800)
    await w.loadFile(file, { query: { module: "mkcert", selected: "0", baseDir: "/private/tmp/flyenv-mkcert", lang, theme, elementPlusLocale: "flyenv" } })
    await until("document.querySelectorAll('.el-table__body .el-table__row').length === 3")
    const titles = lang === "en" ? ["Service", "Version", "Certificates"] : ["服务", "版本管理", "证书"]
    assert.deepEqual(await labels(tabs), titles)
    assert.deepEqual(await labels(selected), [titles[0]])
    await shot(prefix, "service", lead)
    await click(tabs, 1)
    await until("document.querySelectorAll('.version-manager .el-radio-button').length === 2")
    assert.deepEqual(await labels(sources), ["Static", "Homebrew"])
    await click(sources)
    await until("document.querySelectorAll('.el-table-v2__row').length === 1")
    await shot(prefix, "static", ".card-header, " + sources + ", .el-table-v2__header-cell, .el-table-v2__row")
    await click(sources, 1)
    await wait(400)
    assert.equal(await js("window.failure"), undefined)
    await until("document.querySelectorAll('.el-table__row').length === 1")
    await shot(prefix, "brew", lead + ", " + sources)
    await click(tabs, 2)
    await until("!!document.querySelector('.el-empty')")
    const certs = ".el-card__header, .el-select, .el-card__body, .el-empty, .el-card__footer, .el-card button, .rounded-lg, .font-mono, .text-amber-500"
    const actions = ".el-card__header button"
    assert.equal(await js("document.querySelector('.el-card__header button:last-child').disabled"), true)
    await shot(prefix, "certs-empty", certs)
    await js("window.populate()")
    await until("document.querySelectorAll('.el-card__body .font-mono').length === 4")
    await shot(prefix, "certs", certs)
    await click(".el-select__wrapper")
    await until("!!document.querySelector('.el-select-dropdown__item')?.offsetHeight")
    await shot(prefix, "options", certs + ", .el-select-dropdown__item")
    await click(".el-select-dropdown__item", 1)
    await click(actions, 1)
    await until("!!document.querySelector('.el-card__footer button')")
    assert.deepEqual(await js("window.recorded"), {ids: [1,2],bin: "/private/tmp/flyenv-mkcert/app/mkcert/1.4.4/mkcert"})
    await shot(prefix, "signing", certs)
    await js("window.finish()")
    await shot(prefix, "confirm", certs)
    await click(".el-card__footer button")
    await until("!!document.querySelector('.text-amber-500')")
    await shot(prefix, "results", certs)
    await js("window.noVersions()")
    await shot(prefix, "certs-no-version", certs)
    console.log("MKCERT_PASS " + prefix)
  }
}
