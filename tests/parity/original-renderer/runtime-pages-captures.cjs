const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector) => js("document.querySelector(" + JSON.stringify(selector) + ").click()")
  const labels = (selector) =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const shot = async (name, selector) => {
    await wait(460)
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

  const move = (x = 2, y = 2) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
  const hover = async selector => {
    const xy = await js("(() => {const r=document.querySelector(" + JSON.stringify(selector) +
      ").getBoundingClientRect();return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()")
    move(...xy)
  }
  const menu = async () => {
    await hover(".el-table__row td:last-child .status")
    await until("document.querySelector('.host-list-menu')?.offsetWidth")
  }
  const states = {
    erlang: ["Homebrew", "MacPorts"],
    zig: ["Static", "Homebrew", "MacPorts"],
    dotnet: ["Static", "Homebrew", "MacPorts"],
    gradle: ["Static", "Homebrew", "MacPorts", "SDKMAN"],
  }
  const urls = {
    erlang: "https://github.com/erlang/otp/releases/",
    zig: "https://ziglang.org/download/",
    gradle: "https://gradle.org/releases/",
  }
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const sources = ".version-manager .el-radio-button"
  const boxes = ".el-radio-button,.card-header,th,.el-table__row,.el-table-v2__header-cell,.el-table-v2__row,.el-table__empty-text,.card-header button"
  const select = (selector, index) => js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    for (const [module, names] of Object.entries(states)) {
      const prefix = lang + "-" + module
      w.setContentSize(width, 800)
      move()
      await w.loadFile(path.join(root, "capture-build/index.html"), { query: { module, lang, theme } })
      await until("document.querySelectorAll('.el-table__row').length===2")
      assert.deepEqual(await js("[innerWidth,innerHeight]"), [width,800])
      const titles = lang === "zh" ? ["服务", "版本管理"] : ["Service", "Version"]
      if (module !== "gradle") {
        const title = {
          erlang: lang === "zh" ? "Erlang 项目" : "Erlang Project",
          dotnet: lang === "zh" ? ".NET项目" : ".NET Projects",
          zig: lang === "zh" ? "Zig项目" : "Zig Projects",
        }[module]
        titles.unshift(title)
        assert.equal(title, await js("document.querySelector('.card-header .left span').innerText.trim()"))
        assert.equal((await labels("thead th")).length, 7)
        assert.ok(await js("document.querySelector('.el-table__row').innerText.includes('http://127.0.0.1:3000')"))
        await shot(prefix + "-list", boxes)
        await js("(() => {const w=document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap'); w.scrollLeft=w.scrollWidth})()")
        await wait(250)
        await menu()
        const items = await labels(".host-list-menu li")
        assert.equal(items.length, module === "dotnet" ? 14 : 13)
        assert.equal(items.filter(name => name.includes("Visual Studio Code")).length, module === "dotnet" ? 2 : 1)
        await shot(prefix + "-menu", ".host-list-poper,.host-list-menu li,.el-table__row .status")
        move()
        await select(tabs, 1)
      }
      await until("document.querySelectorAll('th.el-table__cell').length===6")
      assert.deepEqual(await labels(tabs), titles)
      assert.equal(await js("window.requestedVersions"),module)
      await shot(prefix + "-service", boxes)
      await select(tabs, titles.length - 1)
      await until("document.querySelector('.version-manager .el-radio-button.is-active')")
      assert.deepEqual(await labels(sources), names)
      const link = ".version-manager .card-header .left button"
      assert.equal(await js("document.querySelectorAll('" + link + "').length"), Number(module in urls))
      if (module in urls) {
        await click(link)
        assert.equal(await js("window.link"), urls[module])
      }
      for (const [index, name] of names.entries()) {
        if (index) await select(sources, index)
        const empty = module === "dotnet" && name === "MacPorts"
        const selector = name === "Static" ? ".el-table-v2__row" : empty ? ".el-table__empty-text" : ".el-table__row"
        await until("document.querySelector('" + selector + "')?.offsetWidth")
        assert.deepEqual(await labels(sources + ".is-active"), [name])
        const count = name === "Static" || name === "SDKMAN" || (module === "erlang" && name === "Homebrew") ? 2 : 1
        assert.equal((await labels(selector)).length, count)
        await shot(prefix + "-" + name.toLowerCase(), boxes)
      }
    }
  }
}
