const assert = require("node:assert/strict")

// Two service projects, no extra config files. Only the in-memory adapter accepts sorting.
module.exports = async ({ w, js, wait, until, capture, click, buttonLabels, profile }) => {
  const { module, projects, rows } = profile
  const first = ".el-table__row:first-child "
  const port = first + "input[inputmode=numeric]"
  const more = first + "td:last-child .status"
  const menu = ".host-list-poper .host-list-menu"
  const inside = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const point = async (selector, fraction = 0.5) => {
    const [x, y] = await inside((sel, k) => {
      const r = document.querySelector(sel).getBoundingClientRect()
      return [Math.floor(r.x + r.width / 2), Math.floor(r.y + r.height * k)]
    }, selector, fraction)
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await wait(250)
    return { x, y }
  }
  const press = async (selector, fraction) => {
    const xy = await point(selector, fraction)
    for (const type of ["mouseDown", "mouseUp"])
      w.webContents.sendInputEvent({ type, ...xy, button: "left", clickCount: 1 })
  }
  const shot = async (name, ...selectors) => {
    await capture(module + "-" + name)
    const boxes = await inside(list => list.map(sel => {
      const e = document.querySelector(sel)
      const { x, y, width, height } = e.getBoundingClientRect()
      const s = getComputedStyle(e)
      return [sel, x, y, width, height, s.fontSize, s.color, s.backgroundColor, s.opacity]
    }), selectors)
    console.log(module + "-" + name + "-controls", JSON.stringify(boxes))
  }

  assert.equal(projects.length, 2)
  const running = !!projects[0].state?.isRun
  await point(first + "td:nth-child(3)")
  await until("document.querySelector('tr.el-table__row:hover .status')?.offsetWidth > 0")
  await shot("hover", first + "td:first-child", first + (running ? ".status.running" : ".status.start"),
    more, ".card-header .el-input__wrapper")
  {
    const comment = first + "td:nth-child(5) span.truncate"
    await point(comment)
    await inside(sel => document.querySelector(sel).dispatchEvent(new MouseEvent("mouseenter")), comment)
    const expected = JSON.stringify(projects[0].comment)
    await until("Array.from(document.querySelectorAll('.el-popover')).some(e => e.offsetWidth && e.innerText.trim() === " + expected + ")")
    await shot("comment", ".el-popover:not(.host-list-poper)")
    await point(first + "td:nth-child(3)")
    await wait(350)
  }
  await inside(sel => document.querySelector(sel).dispatchEvent(new MouseEvent("dblclick", { bubbles: true })),
    first + "td:nth-child(3)")
  await until("!!document.querySelector('input[inputmode=numeric]')")
  assert.equal(await inside(sel => document.querySelector(sel).value, port), String(projects[0].projectPort))
  assert.equal(await inside(sel => document.querySelector(sel).childElementCount, first + "td:nth-child(6) .cell"), 0)
  await shot("quick", first + ".el-input__wrapper", first + ".el-select__wrapper",
    first + "td:nth-child(5) .el-input__wrapper")
  await click(first + ".el-select__wrapper")
  await until("!!document.querySelector('.el-select-dropdown__item')")
  assert.deepEqual(await buttonLabels(".el-select-dropdown__item"), ["Versions set using environment variables",
    ...rows.filter(row => row.version && row.bin && row.enable !== false).map(row => row.version + "-" + row.bin)])
  await shot("versions", ".el-select__popper", ".el-select-dropdown__item")
  // Its left-hand popup covers the port. Close it before sending pointer events to the field.
  await click(first + ".el-select__wrapper")
  await until("!document.querySelector('.el-select__popper')?.offsetWidth")
  await press(port)
  await inside(sel => {
    const input = document.querySelector(sel)
    input.value = "65536"
    for (const type of ["input", "change"]) input.dispatchEvent(new Event(type, { bubbles: true }))
  }, port)
  await until("document.querySelector('.el-input.error input')?.value === '65536' && document.querySelector('.el-message')")
  assert.equal((await buttonLabels(first + "td:nth-child(2)"))[0], "-")
  assert.ok((await buttonLabels(first + "td:nth-child(4)"))[0].includes(projects[0].binBin))
  await shot("invalid", ".el-message", first + ".el-input.error .el-input__wrapper")
  await inside(sel => document.querySelector(sel).dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true })), port)
  await until("!document.querySelector('input[inputmode=numeric]')")
  assert.equal((await buttonLabels(first + "td:nth-child(3)"))[0], String(projects[0].projectPort))
  await until("!document.querySelector('.el-message')")

  const scroll = await inside(() => {
    const wrap = document.querySelector(".el-table__body-wrapper .el-scrollbar__wrap")
    wrap.scrollLeft = wrap.scrollWidth
    return wrap.scrollLeft
  })
  console.log(module, "table scroll", scroll)
  await wait(350)
  await point(more)
  await until("document.querySelector('.host-list-menu')?.offsetWidth")
  const labels = await inside(sel => Array.from(document.querySelector(sel).children, e => e.innerText.trim()), menu)
  assert.deepEqual(labels, ["Open", "Edit", "Run in Terminal", "Project Environment", "Copy Project Folder Path",
    "Log", "Open In Terminal", "Open In Visual Studio Code", "Open In PhpStorm", "Open In WebStorm",
    "Open In Sublime Text", "Sort", "Delete"])
  assert.equal(await inside(sel => document.querySelector(sel).classList.contains("disabled"), menu + " li:nth-child(3)"), running)
  await shot("menu", more, ".host-list-poper", menu + " li", menu + " li:nth-child(3) span", menu + " li:nth-last-child(2)")
  await press(menu + " li:nth-child(4)")
  await until("window.envRead && window.visibleEditorValues().length === 1")
  assert.equal(await js("window.envRead"), projects[0].path + "/.flyenv")
  assert.equal(await js("document.querySelectorAll('.host-vhost .tool button').length"), 4)
  assert.ok((await js("window.visibleEditorValues()[0]")).includes(projects[0].binPath))
  await shot("env", ".el-drawer", ".host-vhost .nav", ".monaco-editor", ".host-vhost .tool")
  await press(".host-vhost .nav .left")
  await until("!document.querySelector('.el-drawer')")
  await point(more)
  await until("document.querySelector('.host-list-menu')?.offsetWidth")
  await press(menu + " li:nth-last-child(2)")
  await until("!!document.querySelector('.host-sort-poper .el-slider__button')")
  const track = ".host-sort .el-slider__runway"
  await shot("sort", ".host-sort-poper", track, ".host-sort .el-slider__button")
  await press(track, 0.94)
  await until("!!document.querySelector('.el-table__row:last-child.is-sorting')")
  const reversed = projects.map(row => row.path).reverse()
  assert.deepEqual(await buttonLabels(".project-list-cell-id"), reversed)
  assert.equal(await js("window.sortedPaths"), undefined)
  await shot("moved", ".el-table__row.is-sorting td:first-child", ".host-sort .el-slider__button")
  await press(".card-header .left span")
  await until("!!window.sortedPaths")
  assert.deepEqual(await js("window.sortedPaths"), reversed)
  console.log(module, "Verified hover, quick edit, invalid port, cancellation, menu, environment and deferred sort save.")
}
