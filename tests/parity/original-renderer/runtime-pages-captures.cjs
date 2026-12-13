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
  const sdkmanMissing = process.env.FLYENV_CAPTURE_MODULE === "sdkman-missing"
  const states = process.env.FLYENV_CAPTURE_MODULE === "rust" ? { rust: ["Static", "Homebrew"] } : {
    erlang: ["Homebrew", "MacPorts"],
    zig: ["Static", "Homebrew", "MacPorts"],
    dotnet: ["Static", "Homebrew", "MacPorts"],
    gradle: ["Static", "Homebrew", "MacPorts", "SDKMAN"],
  }
  const urls = {
    rust: "https://forge.rust-lang.org/infra/other-installation-methods.html#standalone-installers",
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
      if (sdkmanMissing && module !== "gradle") continue
      const prefix = lang + "-" + module
      w.setContentSize(width, 800)
      move()
      const query = { module, lang, theme }
      if (sdkmanMissing) query.sdkmanMissing = "1"
      await w.loadFile(path.join(root, "capture-build/index.html"), { query })
      await until("document.querySelectorAll('.el-table__row').length===2")
      assert.deepEqual(await js("[innerWidth,innerHeight]"), [width,800])
      const titles = lang === "zh" ? ["服务", "版本管理"] : ["Service", "Version"]
      if (module !== "gradle") {
        const title = {
          rust: lang === "zh" ? "Rust项目" : "Rust Projects",
          erlang: lang === "zh" ? "Erlang 项目" : "Erlang Project",
          dotnet: lang === "zh" ? ".NET项目" : ".NET Projects",
          zig: lang === "zh" ? "Zig项目" : "Zig Projects",
        }[module]
        titles.unshift(title)
        if (module === "rust") titles.push("Rustup")
        assert.equal(title, await js("document.querySelector('.card-header .left span').innerText.trim()"))
        assert.equal((await labels("thead th")).length, 7)
        assert.ok(await js("document.querySelector('.el-table__row').innerText.includes('http://127.0.0.1:3000')"))
        await shot(prefix + "-list", boxes)
        await js("(() => {const w=document.querySelector('.el-table__body-wrapper .el-scrollbar__wrap'); w.scrollLeft=w.scrollWidth})()")
        await wait(250)
        await menu()
        const items = await labels(".host-list-menu li")
        assert.equal(items.length, ["dotnet", "rust"].includes(module) ? 14 : 13)
        assert.equal(items.filter(name => name.includes("Visual Studio Code")).length, module === "dotnet" ? 2 : 1)
        await shot(prefix + "-menu", ".host-list-poper,.host-list-menu li,.el-table__row .status")
        if (module === "rust") {
          assert.ok(items[11].includes("RustRover"))
          await click(".host-list-menu li:nth-child(12)")
          assert.deepEqual(await js("window.opened"), ["/private/tmp/flyenv-projects/rust/api", "RustRover"])
        }
        move()
        await select(tabs, 1)
      }
      await until("document.querySelectorAll('th.el-table__cell').length===6")
      assert.deepEqual(await labels(tabs), titles)
      assert.equal(await js("window.requestedVersions"),module)
      if (!sdkmanMissing) await shot(prefix + "-service", boxes)
      await select(tabs, module === "gradle" ? 1 : 2)
      await until("document.querySelector('.version-manager .el-radio-button.is-active')")
      assert.deepEqual(await labels(sources), names)
      const link = ".version-manager .card-header .left button"
      assert.equal(await js("document.querySelectorAll('" + link + "').length"), Number(module in urls))
      if (module in urls) {
        await click(link)
        assert.equal(await js("window.link"), urls[module])
      }
      if (sdkmanMissing) {
        await sdkman({ lang, prefix, tabs, sources, boxes, labels, until, select, click, shot, js })
        continue
      }
      for (const [index, name] of names.entries()) {
        if (index) await select(sources, index)
        const empty = module === "dotnet" && name === "MacPorts"
        const selector = name === "Static" ? ".el-table-v2__row" : empty ? ".el-table__empty-text" : ".el-table__row"
        await until("document.querySelector('" + selector + "')?.offsetWidth")
        assert.deepEqual(await labels(sources + ".is-active"), [name])
        const count = name === "Static" && module === "rust" ? 3 :
          name === "Static" || name === "SDKMAN" || (module === "erlang" && name === "Homebrew") ? 2 : 1
        assert.equal((await labels(selector)).length, count)
        await shot(prefix + "-" + name.toLowerCase(), boxes)
      }
      if (module === "rust") await rustup({ lang, prefix, tabs, sources, boxes, labels, until, select, click, shot, js, hover, move })
    }
  }
}

async function sdkman({ lang, prefix, tabs, sources, boxes, labels, until, select, click, shot, js }) {
  const capture = name => shot(prefix + "-sdkman-" + name,
    boxes + ",pre.app-html-block,pre.app-html-block a,.el-card__body button,.el-card__footer,.el-card__footer button,.xterm")
  const zh = lang === "zh"
  const primary = ".el-card__body button.el-button--primary"
  const footer = ".el-card__footer button"
  const notice = "pre.app-html-block"
  const refresh = ".version-manager .card-header > button"
  const missing = () => until("!!document.querySelector('pre.app-html-block a')")
  const expected = {
    lines: ["brew install bash", 'curl -s "https://get.sdkman.io" | $(brew --prefix)/bin/bash'],
    oneFile: false, reportExitCode: false,
  }
  await select(sources, 3)
  await missing()
  assert.deepEqual(await labels(sources + ".is-active"), ["SDKMAN"])
  assert.deepEqual(await labels(notice), [zh ? "未检测到 SDKMAN\n如需安装 SDKMAN, 可点击安装按钮进行安装" :
    "SDKMAN not found\nTo install SDKMAN, click the install button to proceed"])
  assert.deepEqual(await labels(primary), [zh ? "安装" : "Install"])
  await capture("missing")
  // The isolated renderer disallows inline event handlers. Inspect the original translated markup.
  assert.equal(await js("document.querySelector('pre.app-html-block a').getAttribute('onclick')"),
    "openUrl('https://sdkman.io/')")
  await click(refresh)
  assert.deepEqual(await js("[sdkmanFixture.checks, sdkmanFixture.fetches]"), [0, 0])
  await click(primary)
  await until("sdkmanFixture.commands.length === 1")
  assert.deepEqual(await js("sdkmanFixture.commands[0]"), expected)
  assert.deepEqual(await labels(footer), [zh ? "取消" : "Cancel"])
  assert.ok(await js("!!document.querySelector('.card-header > button:disabled .fa-spin')"))
  await capture("running")
  await select(tabs, 0)
  await until("document.querySelectorAll('th.el-table__cell').length === 6")
  await select(tabs, 1)
  await until("!!document.querySelector('.xterm')")
  assert.deepEqual(await labels(sources + ".is-active"), ["SDKMAN"])
  assert.equal(await js("sdkmanFixture.commands.length"), 1)
  await click(footer)
  await missing()
  await until("sdkmanFixture.stops === 1")
  assert.deepEqual(await js("[sdkmanFixture.checks, sdkmanFixture.fetches]"), [0, 0])
  await click(primary)
  await until("sdkmanFixture.commands.length === 2")
  assert.deepEqual(await js("sdkmanFixture.commands[1]"), expected)
  await js("sdkmanFixture.finish()")
  await until("!!document.querySelector('.el-card__footer .el-button--primary')")
  assert.deepEqual(await labels(footer), [zh ? "确定" : "OK"])
  assert.deepEqual(await js("[sdkmanFixture.checks, sdkmanFixture.fetches]"), [0, 0])
  await capture("complete")
  await click(footer)
  await missing()
  assert.deepEqual(await js("[sdkmanFixture.checks, sdkmanFixture.fetches]"), [1, 0])
  await js("sdkmanFixture.broadcast()")
  await until("document.querySelectorAll('.el-table__row').length === 2")
  assert.deepEqual(await js("[sdkmanFixture.checks, sdkmanFixture.fetches]"), [1, 1])
  assert.deepEqual(await labels(footer), [])
  await capture("detected")
}

async function rustup({ lang, prefix, tabs, sources, boxes, labels, until, select, click, shot, js, hover, move }) {
  const capture = name => shot(prefix + "-rustup-" + name, boxes + ",.el-input,.el-card__footer,.xterm,.el-card__body button")
  const rows = ".el-table__row"
  const names = rows + " td:first-child .pl-12"
  const zh = lang === "zh"
  const search = async text => {
    await js(`(() => {
      const input = document.querySelector("thead input")
      input.value = ${JSON.stringify(text)}
      input.dispatchEvent(new Event("input", {bubbles:true}))
    })()`)
  }
  await select(tabs, 3)
  await until("document.body.innerText.includes('Install Rustup?')")
  assert.deepEqual(await labels(sources), zh ? ["版本", "目标平台"] : ["Version", "Target Platforms"])
  await capture("missing")
  await js("window.rustFixture.available = true")
  await select(tabs, 1)
  await until("document.querySelectorAll('th.el-table__cell').length === 6")
  await select(tabs, 3)
  await until("document.querySelectorAll('.el-table__row').length === 3")
  assert.equal((await labels("thead th")).length, 4)
  assert.deepEqual(await labels(names), ["1.85.0", "1.84.0", "1.83.0"])
  await click(names)
  assert.equal(await js("window.revealed"), "/private/tmp/flyenv-projects/rust/1.85.0")
  await hover(rows + ":nth-child(2) td:nth-child(3)")
  await capture("versions")
  move()
  await search("1.84")
  await until("document.querySelectorAll('.el-table__row').length === 1")
  assert.deepEqual(await labels(names), ["1.84.0"])
  await capture("version-filter")
  await search("")
  await select(sources, 1)
  await until("document.querySelectorAll('.el-table__row').length === 3")
  assert.equal((await labels("thead th")).length, 3)
  assert.deepEqual(await labels(names), ["aarch64-apple-darwin", "wasm32-unknown-unknown", "x86_64-apple-darwin"])
  await click(names)
  assert.equal(await js("window.copied"), "aarch64-apple-darwin")
  await capture("targets")
  await search("wasm")
  await until("document.querySelectorAll('.el-table__row').length === 1")
  assert.deepEqual(await labels(names), ["wasm32-unknown-unknown"])
  await capture("target-filter")
  const footer = ".el-card__footer button"
  await click(rows + " td:last-child button")
  await until("window.rustFixture.commands.length === 1")
  assert.equal(await js("window.rustFixture.commands[0]"), "rustup target add wasm32-unknown-unknown")
  assert.deepEqual(await labels(footer), [zh ? "取消" : "Cancel"])
  await capture("running")
  await click(footer)
  await until("window.rustFixture.stops === 1 && !!document.querySelector('.el-table__row')")
  await select(sources, 0)
  await until("!!document.querySelector('.current-set .current-not')")
  await js("document.querySelector('.current-set .current-not').dispatchEvent(new MouseEvent('click', { bubbles: true }))")
  await until("window.rustFixture.commands.length === 2")
  assert.equal(await js("window.rustFixture.commands[1]"), "rustup default 1.84.0")
  await js("window.rustFixture.finish()")
  await until("!!document.querySelector('.el-card__footer .el-button--primary')")
  await capture("complete")
  await click(footer)
  await until("document.querySelectorAll('.el-table__row').length === 3")
  assert.equal(await js("document.querySelectorAll('.el-card__footer').length"), 0)
  await click(rows + ":nth-child(3) td:last-child button")
  await until("window.rustFixture.commands.length === 3")
  assert.equal(await js("window.rustFixture.commands[2]"), "rustup install 1.83.0")
  await click(footer)
  await until("window.rustFixture.stops >= 2 && document.querySelectorAll('.el-table__row').length === 3")
}
