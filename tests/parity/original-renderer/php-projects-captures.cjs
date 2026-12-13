const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector) => js("document.querySelector(" + JSON.stringify(selector) + ").click()")
  const labels = (selector) =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const shot = async (name, selector) => {
    await wait(450)
    const boxes =
      await js(`[...document.querySelectorAll(${JSON.stringify(selector)})].filter(e=>e.offsetWidth).map(e=>{
        const {x,y,width,height}=e.getBoundingClientRect()
        const s=getComputedStyle(e)
        return [e.classList[0]||e.localName,e.innerText.trim().slice(0,52),x,y,width,height,s.fontSize,s.color]
      })`)
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(
      path.join(root, "original-" + name + ".png"),
      (await w.webContents.capturePage()).toPNG(),
    )
  }

  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-php-projects"
    w.setContentSize(width, 800)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await w.loadFile(path.join(root, "capture-build/index.html"), {
      query: { module: "composer", lang, theme },
    })
    await until("document.querySelectorAll('.el-table__row').length===2")
    assert.equal(await js("tabs.php"), 0)
    const tabs = await labels(".soft-index-panel>.el-radio-group .el-radio-button")
    assert.equal(tabs.length, 5)
    assert.equal(tabs[0], await js("document.querySelector('.card-header .left span').innerText.trim()"))
    assert.ok(await js("document.querySelector('.el-table__row').innerText.includes('http://127.0.0.1:8080')"))
    await shot(prefix, ".card-header,.el-radio-button,th,.el-table__row,td,.project-list-cell-id,.el-button")
    await click(".card-header button")
    await until("document.querySelector('.host-edit .nav button')?.offsetWidth")
    assert.equal(await js("document.querySelector('.host-edit .port-set input').value"), "3000")
    await shot(prefix + "-add", ".el-drawer,.host-edit .nav,.plant-title,.main-wapper .main,.host-edit input,.host-edit textarea")
    await click(".host-edit .el-select__wrapper")
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
    const choices = await labels(".el-select-dropdown__item")
    assert.equal(choices.length, 3)
    assert.deepEqual(choices.slice(1), [
      "8.4.23-/private/tmp/flyenv-php/php-8.4.23/bin/php84",
      "8.3.32-/private/tmp/flyenv-php/php-8.3.32/bin/php",
    ])
    await shot(prefix + "-cli", ".host-edit .el-select__wrapper,.el-select-dropdown__item")
    await click(".host-edit .nav .left")
    await until("!document.querySelector('.host-edit')")

    // The original table scrolls horizontally at both captured sizes.
    await js(`(() => {
      const wrap = document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap')
      wrap.scrollLeft = wrap.scrollWidth
    })()`)
    await wait(150)
    const [x, y] = await js(`(() => {
      const r = document.querySelector('.el-table__row td:last-child .status').getBoundingClientRect()
      return [Math.round(r.x + r.width / 2), Math.round(r.y + r.height / 2)]
    })()`)
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await until("document.querySelector('.host-list-menu')?.offsetWidth")
    const items = await labels(".host-list-menu li")
    assert.equal(items.length, 13)
    assert.ok(items.some(item => item.includes("PhpStorm")))
    assert.ok(!items.some(item => item.includes("nodejs.")))
    await shot(prefix + "-menu", ".host-list-poper,.host-list-menu li,.el-table__row .status")
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await until("!document.querySelector('.host-list-menu')?.offsetWidth")
    await js("document.querySelector('.el-table__row td:nth-child(4)').dispatchEvent(new MouseEvent('dblclick',{bubbles:true}))")
    await until("document.querySelector('.el-table__row .el-select__wrapper')?.offsetWidth")
    await click(".el-table__row .el-select__wrapper")
    await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
    assert.deepEqual(await labels(".el-select-dropdown__item"), choices)
    await shot(prefix + "-quick", ".el-table__row input,.el-table__row .el-select__wrapper,.el-select-dropdown__item")
  }
}
