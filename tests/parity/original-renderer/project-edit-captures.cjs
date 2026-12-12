const assert = require("node:assert/strict")

// ProjectEdit.vue submits to memory. No project operations or system dialogs are allowed.
module.exports = async ({ w, js, wait, until, capture, click, buttonLabels, profile }) => {
  const { module, projects, rows } = profile
  assert.ok(projects.length > 0 && projects.length <= 2 && !projects[0].additionalProjectPorts?.length)
  const running = !!projects[0].state?.isRun
  const run = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const form = ".host-edit"
  // ProjectEdit alternates titles and cards, with no IDs for individual sections.
  const main = i => form + " .main-wapper > .main:nth-child(" + (2 * i) + ")"
  const scroll = form + " .el-scrollbar__wrap"
  const primary = form + " .port-set input"
  const save = form + " .nav button"
  const closed = () => until("!document.querySelector('.host-edit')")
  const value = selector => run(s => document.querySelector(s).value, selector)
  const fill = (selector, text) => run((s, v) => {
    const el = document.querySelector(s)
    el.value = v
    for (const type of ["input", "change"]) el.dispatchEvent(new Event(type, { bubbles: true }))
  }, selector, text)
  const pick = async (selector, path, kind = "openFile") => {
    await run(file => { window.pickFile = file }, path)
    await click(selector + " .icon-block")
    await until("!window.pickFile")
    assert.equal(await js("window.pickerOptions[0]"), kind)
  }
  const shot = async (state, ...selectors) => {
    await capture(module + "-" + state)
    const boxes = await run(list => list.map(sel => {
      const el = document.querySelector(sel)
      const { x, y, width, height } = el.getBoundingClientRect()
      const s = getComputedStyle(el)
      return [sel, x, y, width, height, s.fontSize, s.fontWeight, s.color, s.backgroundColor,
        s.borderBottomColor, s.borderRadius]
    }), selectors)
    console.log(module + "-" + state + "-controls", JSON.stringify(boxes))
  }
  const open = async edit => {
    if (!edit) await click(".card-header button")
    else {
      const [x, y] = await run(() => {
        const wrap = document.querySelector(".el-table__body-wrapper .el-scrollbar__wrap")
        wrap.scrollLeft = wrap.scrollWidth
        const el = document.querySelector(".el-table__row td:last-child .status")
        const r = el.getBoundingClientRect()
        return [Math.floor(r.x + r.width / 2), Math.floor(r.y + r.height / 2)]
      })
      w.webContents.sendInputEvent({ type: "mouseMove", x, y })
      await until("document.querySelector('.host-list-menu')?.offsetWidth")
      await click(".host-list-menu li:nth-child(2)")
    }
    await until("!!document.querySelector('.host-edit .nav button')")
    await wait(400)
    assert.deepEqual(await buttonLabels(".host-edit .nav > *"), [edit ? "Edit" : "Add", "Save"])
    assert.deepEqual(await buttonLabels(".host-edit .plant-title"), [
      "Basic Info", "Version", "Run Settings", "Port Settings", "Environment Variable", "Config File", "Log File", "PID File Path",
    ])
  }

  const jump = async i => {
    await run((s, card) => {
      const wrap = document.querySelector(s)
      wrap.scrollTop += document.querySelector(card).getBoundingClientRect().top - 125
    }, scroll, main(i))
    await wait(200)
  }
  await open(false)
  assert.equal(await value(primary), "3000")
  assert.equal(await value(main(1) + " input"), "")
  if (!running) await shot("new", ".el-overlay", ".host-edit-drawer", ".host-edit .nav", ".host-edit .nav .left", save,
    scroll, ".host-edit .plant-title", main(1), main(1) + " input", main(1) + " .icon-block",
    main(1) + " .ssl-switch", ".host-edit .el-switch__core", main(2) + " .el-select__wrapper",
    main(3) + " .el-radio-button__inner", main(3) + " textarea", primary)
  await fill(primary, "0")
  await click(save)
  const errors = () => js("document.querySelectorAll('.host-edit .error').length")
  assert.equal(await errors(), 3)
  await fill(primary, "3000")
  assert.equal(await errors(), 2)
  await fill(main(1) + " input", "temporary")
  assert.equal(await errors(), 0)
  await fill(main(1) + " input", "")
  await click(main(1) + " .el-switch")
  assert.deepEqual(await buttonLabels(".host-edit .plant-title"), ["Basic Info", "Version"])
  if (!running) await shot("nonservice", main(1) + " .el-switch__core")
  for (const type of ["mouseDown", "mouseUp"])
    w.webContents.sendInputEvent({ type, x: 410, y: 500, button: "left", clickCount: 1 })
  await wait(400)
  assert.ok(await js("!!document.querySelector('.host-edit')"))
  await click(".host-edit .nav .left")
  await closed()
  assert.equal(await js("window.submitted"), undefined)

  await open(false)
  await click(main(3) + " .el-radio-button", 1)
  await pick(main(3), "/service-proof/dir/run.sh")
  assert.equal(await value(main(1) + " .path-choose input"), "/service-proof/dir")
  if (!running) await shot("file", main(3) + " .path-choose input", main(3) + " .icon-block")
  await click(main(3) + " .el-radio-button", 0)
  assert.equal(await value(main(3) + " textarea"), "./run.sh")
  for (const type of ["keyDown", "keyUp"])
    w.webContents.sendInputEvent({ type, keyCode: "Escape" })
  await closed()
  assert.equal(await js("window.submitted"), undefined)

  await open(true)
  assert.equal(await value(primary), String(projects[0].projectPort))
  await shot(running ? "active" : "edit", main(1) + " input", main(3) + " textarea")
  assert.equal(await value(main(1) + " input"), projects[0].comment)
  await click(main(2) + " .el-select__wrapper")
  await until("document.querySelector('.el-select-dropdown__item')?.offsetWidth")
  const versions = rows.filter(v => v.version && v.bin && v.enable !== false)
  assert.deepEqual(await buttonLabels(".el-select-dropdown__item"), [
    "Versions set using environment variables", ...versions.map(v => v.version + "-" + v.bin),
  ])
  if (running) await shot("choices", ".el-select__popper", ".el-select-dropdown__item")
  await click(".el-select-dropdown__item", 1)

  await jump(4)
  await click(main(4) + " button")
  const extra = main(4) + " input[aria-label]"
  const error = main(4) + " .text-red-500"
  await fill(extra, String(projects[0].projectPort))
  await click(save)
  assert.equal(await js("document.querySelectorAll('.host-edit input.error').length"), 1)
  assert.equal(await js("window.submitted"), undefined)
  if (!running) await shot("duplicate", extra, error)
  await fill(extra, " 04100 ")
  assert.deepEqual(await buttonLabels(error), [])
  await fill(primary, "65536")
  await click(save)
  assert.equal((await buttonLabels(error)).length, 1)
  if (!running) await shot("ports", primary, extra, error, main(4) + " button", main(4) + " p")
  await fill(primary, "03000")
  assert.deepEqual(await buttonLabels(error), [])
  await jump(5)
  await click(main(5) + " .el-radio-button", 1)
  await fill(main(5) + " textarea", "TEST_LABEL=sample\nPORT=3000")
  if (!running) await shot("specify", main(5) + " textarea", main(5) + " .el-radio-button__inner")
  await click(main(5) + " .el-radio-button", 2)
  assert.equal(await value(main(5) + " .path-choose input"), projects[0].envFile)
  // Original calls chooseRoot('envFile') with the directory default.
  await pick(main(5), "/service-proof/env", "openDirectory")
  await fill(main(5) + " .path-choose input", "fixture.env")
  for (const [i, name] of [[6, "server.toml"], [7, "server.log"]]) {
    const add = form + " .plant-title button"
    await click(add, i - 6)
    await pick(main(i), "/service-proof/" + name)
    assert.equal(await value(main(i) + " input"), name)
  }
  await pick(main(8), "/service-proof/server.pid")
  await jump(8)
  if (!running) await shot("paths", main(5) + " .path-choose input", main(6) + " input", main(6) + " input:nth-child(2)",
    main(7) + " .icon-block", main(8) + " input")
  await click(form + " .plant-title button")
  await click(main(6) + " .path-choose button", 1)
  await click(save)
  await closed()
  const data = await js("window.submitted")
  assert.equal(data.id, projects[0].id)
  assert.equal(data.binBin, versions[0].bin)
  assert.equal(data.binPath, versions[0].path)
  assert.equal(data.binVersion, versions[0].version)
  assert.equal(data.projectPort, 3000)
  assert.deepEqual(data.additionalProjectPorts, [4100])
  assert.equal(data.envVarType, "file")
  assert.equal(data.envFile, "fixture.env")
  assert.equal(data.envVar, "TEST_LABEL=sample\nPORT=3000")
  assert.deepEqual(data.configPath, [{ name: "server.toml", path: "/service-proof/server.toml" }])
  assert.deepEqual(data.logPath, [{ name: "server.log", path: "/service-proof/server.log" }])
  assert.equal(data.pidPath, "/service-proof/server.pid")
  await open(false)
  await pick(main(1), "/service-proof/dir", "openDirectory")
  await fill(primary, "0")
  await click(main(1) + " .el-switch")
  await click(save)
  await closed()
  const added = await js("window.submitted")
  assert.ok(added.id && added.id !== data.id)
  assert.equal(added.comment, "")
  assert.equal(added.path, "/service-proof/dir")
  assert.equal(added.isService, false)
  assert.equal(added.projectPort, 3000)
  assert.equal(added.additionalProjectPorts, undefined)
  assert.equal(added.commandType, "command")
  assert.equal(added.isSudo, false)
  assert.equal(added.envVarType, "none")
  assert.equal(added.binBin, "")
  console.log(module, "Verified close, mask, Escape, validation, selection and submitted draft. Running:", running)
}
