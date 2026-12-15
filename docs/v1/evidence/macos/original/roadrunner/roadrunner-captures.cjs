const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const invoke = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const file = path.join(root, "capture-build/index.html")
  const tabs = ".soft-index-panel > .el-radio-group .el-radio-button"
  const sources = ".version-manager .el-radio-button"
  const projectRows = ".el-table__body .el-table__row"
  const form = ".host-edit"
  const scroll = form + " .el-scrollbar__wrap"
  const menu = ".host-list-poper .host-list-menu"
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
  const value = selector => invoke(s => document.querySelector(s).value, selector)
  const click = (selector, at = 0) => invoke((s, i) => document.querySelectorAll(s)[i].click(), selector, at)
  const shot = async (prefix, state, selectors) => {
    await wait(320)
    const record = {
      prefix, state,
      viewport: await js("[innerWidth, innerHeight, devicePixelRatio]"),
      tableScrollWidth: await js("document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap')?.scrollWidth ?? null"),
      boxes: await measure(defaultBoxes + selectors),
    }
    console.log("ROADRUNNER_LAYOUT " + JSON.stringify(record))
    const png = (await w.webContents.capturePage()).toPNG()
    fs.writeFileSync(path.join(root, "original-" + prefix + "-" + state + ".png"), png)
  }
  const openedForm = async (isEdit, language) => {
    await until("!!document.querySelector('.host-edit .nav button')")
    await wait(350)
    const drawer = await js("[...document.querySelectorAll('.host-edit-drawer')].find(e=>e.offsetWidth).getBoundingClientRect().width")
    assert.equal(drawer, 600)
    assert.deepEqual(await labels(form + " .nav > *"), language === "en"
      ? [isEdit ? "Edit" : "Add", "Save"]
      : [isEdit ? "编辑" : "添加", "保存"])
    assert.deepEqual(await labels(form + " .main:nth-child(4) .el-radio-button"),
      ["PHP Worker", "Existing Config", "Laravel Octane", "Fileserver", "Custom"])
  }
  const closeForm = async () => {
    await click(form + " .nav .left")
    await until("!document.querySelector('.host-edit')")
    assert.equal(await js("window.submitted"), undefined)
  }
  const openFirstEdit = async () => {
    const [x, y] = await js(`(() => {
      const wrapper = document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap')
      wrapper.scrollLeft = wrapper.scrollWidth
      const icon = document.querySelector('${projectRows} td:last-child .status')
      const r = icon.getBoundingClientRect()
      return [Math.floor(r.x + r.width / 2), Math.floor(r.y + r.height / 2)]
    })()`)
    await wait(150)
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await until("document.querySelector('.host-list-poper .host-list-menu')?.offsetWidth")
    await click(menu + " li", 1)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 5, y: 5 })
  }
  const drawerBoxes = ".host-edit-drawer, .host-edit .nav, " + scroll
    + ", .host-edit .plant-title, .host-edit .main, .host-edit input, .host-edit textarea, .host-edit .el-radio-button"

  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-" + width + "-" + theme
    w.setContentSize(width, 800)
    await w.loadFile(file, { query: { module: "roadrunner", lang, theme, elementPlusLocale: "flyenv" } })
    await until("document.querySelector('.el-table__empty-text')?.offsetWidth")
    assert.deepEqual(await js("[innerWidth, innerHeight]"), [width, 800])
    const titles = lang === "en" ? ["RoadRunner Project", "Service", "Version"]
      : ["RoadRunner 项目", "服务", "版本管理"]
    assert.deepEqual(await labels(tabs), titles)
    assert.deepEqual(await labels(selected), [titles[0]])
    assert.equal(await js("document.querySelector('.aside .el-switch input').disabled"), true)
    await shot(prefix, "projects-empty", lead)

    await js("window.showProjects()")
    await until("document.querySelectorAll('.el-table__body .el-table__row').length === 2")
    assert.deepEqual(await labels(projectRows + " td:first-child span"), [
      "/private/tmp/flyenv-roadrunner/projects/Worker project", "/private/tmp/flyenv-roadrunner/projects/Octane project",
    ])
    assert.equal(await js("document.querySelector('.aside .el-switch input').checked"), true)
    await shot(prefix, "projects", lead)

    await click(".card-header button")
    await openedForm(false, lang)
    assert.equal(await value(form + " .port-set input"), "3000")
    assert.equal(await value(form + " textarea"), "rr serve -c .rr.yaml -w .")
    assert.equal(await js("document.querySelector('.host-edit textarea').readOnly"), true)
    await shot(prefix, "project-add", drawerBoxes)
    await closeForm()

    await openFirstEdit()
    await openedForm(true, lang)
    assert.equal(await value(form + " .port-set input"), "38081")
    assert.equal(await value(form + " textarea"), "rr serve -c .rr.yaml -w .")
    assert.equal(await value(form + " .main:nth-child(10) input"), "/private/tmp/flyenv-roadrunner/projects/Worker project/.rr.yaml")
    assert.ok((await labels(form + " .el-select")).some(t => t.includes("8.4.1-")))
    await shot(prefix, "project-edit", drawerBoxes)
    await invoke(s => { document.querySelector(s).scrollTop = 238 }, scroll)
    await shot(prefix, "preset-worker", drawerBoxes)
    const phpSelector = form + " .main:nth-child(6) .el-select"
    await click(phpSelector + " .el-select__wrapper")
    await until("[...document.querySelectorAll('.el-select-dropdown__item')].filter(n => n.offsetWidth).length === 3")
    assert.deepEqual((await labels(".el-select-dropdown__item")).slice(1), [
      "8.4.1-/private/tmp/flyenv-roadrunner/php/8.4.1/bin/php",
      "8.3.2-/private/tmp/flyenv-roadrunner/php/8.3.2/bin/php",
    ])
    await shot(prefix, "php-options", drawerBoxes + ", .el-select-dropdown__item")
    await click(phpSelector + " .el-select__wrapper")
    await until("![...document.querySelectorAll('.el-select-dropdown__item')].some(n => n.offsetWidth)")
    await invoke(s => { const el = document.querySelector(s); el.scrollTop = el.scrollHeight }, scroll)
    await shot(prefix, "project-edit-lower", drawerBoxes)
    assert.equal(await value(form + " .main:nth-child(14) textarea"), "APP_ENV=development")
    for (const [index, name, php, config] of [
      [1, "existing", false, true], [2, "octane", true, false],
      [3, "fileserver", false, true], [4, "custom", false, false],
    ]) {
      await click(form + " .main:nth-child(4) .el-radio-button", index)
      await wait(60)
      assert.equal((await labels(form + " .el-select")).length, php ? 2 : 1)
      assert.equal((await labels(form + " .path-choose")).length, config ? 2 : 1)
      assert.equal(await js("document.querySelector('.host-edit textarea').readOnly"), name !== "custom")
      if (name === "octane")
        assert.equal(await value(form + " textarea"), "/private/tmp/flyenv-roadrunner/php/8.4.1/bin/php artisan octane:start --server=roadrunner --host=127.0.0.1 --port=38081")
      await invoke(s => { document.querySelector(s).scrollTop = 238 }, scroll)
      await shot(prefix, "preset-" + name, drawerBoxes)
    }
    await closeForm()

    await click(tabs, 1)
    await until("document.querySelectorAll('.el-table__body .el-table__row').length === 3")
    assert.equal(await js("window.requestedVersions"), "roadrunner")
    assert.deepEqual(await labels(selected), [titles[1]])
    assert.ok(await js("document.querySelector('.el-table__body .el-table__row:last-child .path.error')"))
    await shot(prefix, "service", lead)

    await click(tabs, 2)
    await until("document.querySelectorAll('.el-table-v2__row').length === 3")
    assert.deepEqual(await labels(selected), [titles[2]])
    assert.deepEqual(await labels(sources), ["Static"])
    assert.deepEqual(await labels(".el-table-v2__row .truncate"), ["RoadRunner-2025.1.3", "2025.1.3", "RoadRunner-2025.1.2", "2025.1.2", "RoadRunner-2025.1.1", "2025.1.1"])
    await click(".version-manager .card-header .left button")
    assert.equal(await js("window.link"), "https://github.com/roadrunner-server/roadrunner/releases")
    await shot(prefix, "static", ".card-header, " + sources + ", .el-table-v2__header-cell, .el-table-v2__row")
    console.log("ROADRUNNER_PASS " + prefix)
  }
}
