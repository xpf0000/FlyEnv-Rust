const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const snapshots = JSON.parse(fs.readFileSync(path.join(root, "bun-deno-snapshots.json"), "utf8"))
  const inside = (fn, ...args) => js("(" + fn.toString() + ")(..." + JSON.stringify(args) + ")")
  const click = (selector, index = 0) => inside((s, i) => document.querySelectorAll(s)[i].click(), selector, index)
  const text = selector => inside(s => Array.from(document.querySelectorAll(s), e => e.innerText.trim()), selector)
  const move = (x,y) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
  const more = async () => {
    const [x, y] = await js(`(() => {
      const box = document.querySelector(".el-table__row td:last-child .status").getBoundingClientRect()
      return [Math.floor(box.x + box.width / 2), Math.floor(box.y + box.height / 2)]
    })()`)
    move(x, y)
    await until("[...document.querySelectorAll('.host-list-menu')].some(e=>e.offsetWidth)")
    return js("[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  }
  const leaveMenu = async () => {
    move(2, 2)
    await until("![...document.querySelectorAll('.host-list-menu')].some(e=>e.offsetWidth)")
  }
  const scroll = async right => {
    const delta = await inside(toEnd => {
      const wrap = document.querySelector(".el-table__body-wrapper .el-scrollbar__wrap")
      wrap.scrollLeft = toEnd ? wrap.scrollWidth : 0
      return wrap.scrollLeft
    }, right)
    assert.equal(delta, right ? 58 : 0)
    await wait(250)
  }
  const shot = async name => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(".el-radio-group,.el-card,.el-card__header,.el-table__row,.el-table__empty-text,.host-list-poper,.host-list-menu li:first-child,.card-header .el-input__wrapper")].filter(e=>e.getClientRects().length).map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      return [e.classList[0] || e.tagName, x,y,width,height]
    })`)
    const columns = await js("[...document.querySelectorAll('th.el-table__cell')].map(e=>[e.innerText,e.clientWidth])")
    console.log(name, JSON.stringify(columns), JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  w.setContentSize(1200, 800)
  for (const module of ["ruby", "perl"]) {
    const ruby = module === "ruby"
    const title = ruby ? "Ruby" : "Perl"
    const profile = snapshots[module]
    const { rows, projects } = profile
    const load = async managers => {
      move(2, 2)
      await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module, managers } })
      await until("document.querySelector('.el-table__empty-text')?.innerText.trim() === 'No Data'")
      assert.deepEqual(await text(".el-radio-button"), [title + " Projects", "Service", "Version"])
    }
    const tab = index => click(".main-right-panel > .el-radio-group .el-radio-button", index)
    const sources = ".version-manager .el-radio-button"
    const selected = () => text(sources + ".is-active")
    await load("both")
    assert.deepEqual(await text("th.el-table__cell"), ["Path", "Links", "Port", "Version", "Comment", "Service", "Operation"])
    assert.equal(await js("document.querySelector('.card-header input').placeholder"), "Search")
    await shot(module + "-empty")
    await js("window.populate(false)")
    await until("document.querySelectorAll('.el-table__row').length === " + projects.length)
    assert.deepEqual(await text(".project-list-cell-id"), projects.map(row => row.path))
    const count = projects.filter(row => row.isService).length
    assert.equal(await js("document.querySelectorAll('.status.start').length"), count)
    await shot(module + "-projects")
    await scroll(true)
    const items = await more()
    console.log(module, "project-menu", JSON.stringify(items))
    assert.equal(items.includes("Open In RubyMine"), ruby)
    assert.deepEqual(items.slice(-2), ["Sort", "Delete"])
    await shot(module + "-menu")
    const editor = ruby ? "RubyMine" : "Sublime"
    const label = ruby ? "Open In RubyMine" : "Open In Sublime Text"
    assert.equal(items.indexOf(label), items.length - 3)
    await inside(name => Array.from(document.querySelectorAll(".host-list-menu li"))
      .find(e => e.offsetWidth && e.innerText.trim() === name).click(), label)
    assert.deepEqual(await js("window.opened"), [projects[0].path, editor])
    await leaveMenu()
    await scroll(false)
    await js("window.populate(true)")
    await until("document.querySelectorAll('.status.running').length === " + count)
    assert.equal(await js("document.querySelectorAll('.status.refresh').length"), count)
    await shot(module + "-running")
    if (projects[0].isService) {
      await scroll(true)
      assert.deepEqual(await more(), items)
      assert.deepEqual(await js("[...document.querySelectorAll('.host-list-menu li.disabled')].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())"), ["Run in Terminal"])
      await leaveMenu()
    }
    await inside(query => {
      const input = document.querySelector(".card-header input")
      input.value = query
      input.dispatchEvent(new Event("input", {bubbles:true}))
    }, projects[0].path)
    const filtered = projects.filter(row => [row.path,row.comment,row.binVersion].some(value => value?.includes(projects[0].path)))
    await until("document.querySelectorAll('.el-table__row').length === " + filtered.length)
    await tab(1)
    await until("document.querySelectorAll('.el-table__row .path').length === " + rows.length)
    assert.equal(await js("window.requestedVersions"), module)
    assert.deepEqual(await text("th.el-table__cell"), ["Version", "Path", "Remark", "Env", "Alias", "Action"])
    assert.deepEqual(await text(".el-table__row td:first-child"), rows.map(row => row.version))
    assert.deepEqual(await text(".el-table__row .path"), rows.map(row => row.path))
    assert.equal(await js("document.querySelectorAll('.status.start,.status.running,.status.refresh').length"), 0)
    await shot(module + "-service")
    const actions = await more()
    assert.deepEqual(actions, ["Add To PATH", "Set Alias"])
    await shot(module + "-service-menu")
    await leaveMenu()
    await tab(2)
    await until("document.querySelector('.version-manager .el-radio-button.is-active')")
    assert.deepEqual(await text(sources), ["Homebrew", "MacPorts"])
    assert.deepEqual(await selected(), ["Homebrew"])
    await click(".card-header .left button")
    const url = ruby ? "oneclick/rubyinstaller2" : "StrawberryPerl/Perl-Dist-Strawberry"
    assert.equal(await js("window.link"), "https://github.com/" + url + "/releases")
    for (const mode of ["brew", "port"]) {
      const brew = mode === "brew"
      if (!brew) await click(sources, 1)
      const packages = profile[mode]
      await until("document.querySelectorAll('.el-table__row').length === " + packages.length)
      assert.deepEqual(await selected(), [brew ? "Homebrew" : "MacPorts"])
      assert.deepEqual(await text("th.el-table__cell"), ["Library", brew ? "Available version" : "Version", "Installed", "Action"])
      assert.deepEqual(await text(".el-table__row .cursor-pointer"), packages.map(row => row.name))
      assert.deepEqual(await text(".el-table__row td:nth-child(2)"), packages.map(row => row.version))
      assert.deepEqual(await text(".el-table__row td:last-child button:last-child"), packages.map(row => row.installed ? "Uninstall" : "Install"))
      await shot(module + "-" + mode)
      for (const [i, row] of packages.entries()) {
        await click(".el-table__row .cursor-pointer", i)
        const verb = row.installed ? "uninstall" : "install"
        const expected = brew ? "brew " + verb + " " + row.name :
          "sudo port clean -v " + row.name + "\nsudo port " + verb + (row.installed ? " --follow-dependents" : "") + " -v " + row.name
        assert.equal(await js("window.copied"), expected)
        console.log(module, mode, "copy", JSON.stringify(expected))
      }
      await click(".card-header > button")
      await until("window.refreshed === " + JSON.stringify(mode))
      await until("!document.querySelector('.el-message')")
    }
    await tab(1)
    await tab(2)
    assert.deepEqual(await selected(), ["MacPorts"])
    await load("port")
    await tab(2)
    await until("document.querySelector('.version-manager .el-radio-button.is-active')")
    assert.deepEqual(await selected(), ["MacPorts"])
    await load("missing")
    await tab(2)
    await until("document.querySelector('.version-manager .el-radio-button.is-active')")
    assert.deepEqual(await selected(), ["Homebrew"])
    await until("document.querySelector('.app-html-block')")
    assert.deepEqual(await text(".el-card__body button"), ["Install"])
    if (ruby) await shot(module + "-brew-missing")
    await click(sources, 1)
    await until("document.querySelector('.app-html-block')?.innerText.includes('Macports')")
    assert.deepEqual(await text(".el-card__body button"), [])
    if (ruby) await shot(module + "-port-missing")
    console.log("Verified", title, "project, service, copy, external link, refresh, source memory and fallback")
  }
}
