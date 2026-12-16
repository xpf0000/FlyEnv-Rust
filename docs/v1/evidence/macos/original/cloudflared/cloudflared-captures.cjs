const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const height = 800
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const web = ".main-block .card-header .left button.button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const labels = selector =>
    js("[...document.querySelectorAll(" + JSON.stringify(selector) + ")].filter(e=>e.offsetWidth).map(e=>e.innerText.trim())")
  const model = value => until("visibleEditorValues().some(t=>t.includes(" + JSON.stringify(value) + "))")
  const visible = selector => "document.querySelector(" + JSON.stringify(selector) + ")?.offsetWidth"
  const open = target => until("cloudflaredProbe.opens.at(-1)===" + JSON.stringify(target))
  const live = (theme, lang, empty, tunnel = false) => w.loadFile(path.join(root, "capture-build/index.html"), {
    query: { module: "cloudflared", tunnel: tunnel ? "1" : "0", theme, lang, elementPlusLocale: "flyenv", empty: empty ? "1" : "0" },
  })

  const shot = async (name, width, lang, theme) => {
    await wait(420)
    const boxes = await js(`[...document.querySelectorAll(
      '#container,.aside,.aside .icon-block,.aside .icon-block svg,.soft-index-panel,.soft-index-panel>.el-radio-group,.main-block,.el-card,.el-card__header,.el-card__body,.el-card__footer,.card-header,.card-header button,.card-header .left button > *,.el-radio-button,th,.el-table__row,.el-table__empty-text,.el-table-v2__header-cell,.el-table-v2__row,.monaco-editor,.minimap,.tool,.el-card__footer button,.el-message,.el-dialog,.el-dialog__footer button,.el-form-item,.el-form-item__error,.el-select,.el-input,.el-select-dropdown__item,.el-table__expanded-cell,.el-dropdown-menu__item,.el-message-box,.el-drawer,.el-switch'
    )].filter(e=>e.offsetWidth && getComputedStyle(e).visibility!=='hidden').map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect(),s=getComputedStyle(e)
      return {name:e.className.baseVal || e.className || e.localName,text:e.innerText?.trim().slice(0,84),
        x,y,width,height,fontFamily:s.fontFamily,fontSize:s.fontSize,color:s.color,background:s.backgroundColor,
        clientWidth:e.clientWidth,scrollWidth:e.scrollWidth,disabled:e.disabled || undefined}
    })`)
    const viewport = await js("[innerWidth,innerHeight,devicePixelRatio]")
    assert.deepEqual(viewport.slice(0,2), [width, height])
    const png = (await w.webContents.capturePage()).toPNG()
    assert.equal(png.readUInt32BE(16), width * viewport[2])
    assert.equal(png.readUInt32BE(20), height * viewport[2])
    console.log("CLOUDFLARED_LAYOUT " + JSON.stringify({name, lang, theme, viewport, boxes}))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), png)
  }
  const windows = [[1200, "en", "light"], [900, "zh", "dark"]]
  for (const [width, lang, theme] of windows) {
    w.setContentSize(width, height)
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    const label = lang + "-" + width + "-" + theme
    const take = name => shot(label + "-cloudflared-" + name, width, lang, theme)
    const service = lang === "en" ? "Service" : "服务"
    const rows = ".el-table__row"
    const count = (sel, n) => until("document.querySelectorAll(" + JSON.stringify(sel) + ").length===" + n)
    const shown = sel => "[...document.querySelectorAll(" + JSON.stringify(sel) + ")].filter(e=>e.offsetWidth)"
    const hit = (sel, i = 0) => js(shown(sel) + "[" + i + "].click()")
    const events = () => js("cloudflaredProbe.requests.map(r=>r.method)")
    const header = ".version-manager .card-header > button"
    const submit = ".el-dialog__footer button.el-button--primary"
    const fields = ".el-dialog .el-form-item .el-input__inner"
    const fill = (index, value) => js("(()=>{const e=" + shown(fields) + "[" + index + "];e.value=" +
      JSON.stringify(value) + ";e.dispatchEvent(new Event('input',{bubbles:true}))})()")
    const fieldValues = () => js(shown(fields) + ".map(e=>e.value)")
    const dropdown = ".el-select-dropdown__item"
    const choose = async (index, option = 0, name) => {
      await hit(".el-dialog .el-select__wrapper", index)
      await until(shown(dropdown) + ".length>" + option)
      if (name) await take(name)
      await hit(dropdown, option)
      await until(shown(dropdown) + ".length===0")
    }
    const dialog = () => until(visible(submit))
    const close = async (confirm = true) => {
      await hit(".el-dialog__footer button", confirm ? 1 : 0)
      await count(".el-dialog", 0)
    }
    const menu = async (isDns, index, name) => {
      const trigger = (isDns ? ".el-table__expanded-cell " : "") + ".el-dropdown svg.fa-icon"
      await until("document.querySelector(" + JSON.stringify(trigger) + ")?.getBoundingClientRect().width")
      const [x,y] = await js("(()=>{const r=document.querySelector(" + JSON.stringify(trigger) + ").getBoundingClientRect();return [Math.round(r.x+r.width/2), Math.round(r.y+r.height/2)]})()")
      w.webContents.sendInputEvent({ type: "mouseMove", x, y })
      await wait(350)
      const items = ".el-dropdown-menu__item"
      if (!await js(shown(items) + ".length")) {
        await js("document.querySelector(" + JSON.stringify(trigger) + ").parentElement.dispatchEvent(new MouseEvent('mouseenter'))")
      }
      await until(shown(items) + ".length===" + (isDns ? 2 : 3))
      if (name) await take(name)
      await hit(items, index)
      w.webContents.sendInputEvent({type: "mouseMove", x: 2, y: 2})
      await until(shown(items) + ".length===0")
    }
    const clickIcon = sel => js("document.querySelector(" + JSON.stringify(sel + " svg") +
      ").dispatchEvent(new MouseEvent('click',{bubbles:true}))")
    const dismiss = () => js("document.querySelectorAll('.el-message .el-message__closeBtn').forEach(b=>b.click())")

    await live(theme, lang, true)
    await until(visible(".el-table__empty-text"))
    assert.deepEqual(await labels(tabs), [service, lang === "en" ? "Version" : "版本管理"])
    assert.deepEqual(await labels(tabs + ".is-active"), [service])
    assert.deepEqual(await js("cloudflaredProbe.catalogs"), ["installed"])
    assert.equal((await labels("th")).length, 6)
    assert.equal(await js("document.querySelector('.aside').classList.contains('fold')"), width < 960)
    await take("empty")
    await live(theme, lang, false)
    await count(rows, 2)
    assert.ok(!await js(visible("button.status.start,button.status.running")))
    await take("installed")
    await click(header)
    assert.deepEqual(await js("cloudflaredProbe.catalogs"), ["installed", "refresh"])
    await click(tabs, 1)
    await count(".el-table-v2__row", 5)
    const sources = ".version-manager .el-radio-button"
    assert.deepEqual(await labels(sources), ["Static", "Homebrew"])
    await take("version-static")
    await click(web)
    await open("https://github.com/cloudflare/cloudflared/releases")
    await click(sources, 1)
    await until("document.querySelector('.version-manager .el-table__row')?.innerText.includes('cloudflared')")
    await take("version-brew")

    await live(theme, lang, true, true)
    await until(visible(".el-table__empty-text"))
    assert.deepEqual(await labels(tabs), [service])
    await take("tunnel-empty")
    await click(header)
    await dialog()
    await until(visible(".el-form-item__error"))
    assert.ok(await js("document.querySelector(" + JSON.stringify(submit) + ").disabled"))
    await take("tunnel-missing")
    await close(false)

    await live(theme, lang, false, true)
    await until(visible(".el-table__empty-text"))
    await wait(180)
    await click(header)
    await dialog()
    await take("tunnel-add")
    const token = "visual-fixture-only-not-a-token"
    await fill(0, token.slice(0,23))
    assert.deepEqual(await events(), [])
    await fill(0, token)
    await until("cloudflaredProbe.closed.length===1")
    await choose(1, 0, "tunnel-zones")
    await fill(3, "dashboard")
    await fill(5, "localhost:8080")
    assert.deepEqual(await fieldValues(), [token, "zone-fixture", "account-fixture", "dashboard", "example.test", "localhost:8080"])
    await take("tunnel-ready")
    await js("cloudflaredProbe.failCreation=true")
    await hit(submit)
    await until(visible(".el-message--error"))
    assert.equal(await js("cloudflaredProbe.saved.length"), 0)
    await take("tunnel-failed")
    await dismiss()
    await js("cloudflaredProbe.failCreation=false")
    await close()
    await count(rows, 2)
    assert.deepEqual(await events(), ["fetchAllZone", "fetchTunnel", "fetchTunnel"])
    assert.equal(await js("cloudflaredProbe.saved[0][0].dns[0].protocol"), undefined)
    await count(".version-manager .el-button--warning", 2)
    await take("tunnel-locked")
    await click(".el-table__expanded-cell .el-table__row button")
    assert.deepEqual(await js("cloudflaredProbe.opens"), [])
    await js("cloudflaredProbe.license.isActive=true")
    await click(".el-table__expand-icon")
    await take("tunnel-collapsed")
    await click(".el-table__expand-icon")
    await until(visible(".el-table__expanded-cell"))
    await menu(false, 0, "tunnel-menu")
    await dialog()
    assert.ok(await js(shown(fields) + "[0].disabled"))
    await take("tunnel-edit")
    await close(false)
    await js("cloudflaredProbe.hold=true")
    await clickIcon("button.status.start")
    await until("!!cloudflaredProbe.finish")
    await take("tunnel-starting")
    await js("cloudflaredProbe.hold=false;cloudflaredProbe.finish()")
    await until(visible("button.status.running"))
    await take("tunnel-running")
    const urls = ".el-table__expanded-cell .el-table__row button.el-button--success"
    await hit(urls)
    await hit(urls, 1)
    assert.deepEqual(await js("cloudflaredProbe.opens"), ["http://dashboard.example.test", "http://localhost:8080"])
    await click(".el-table__expanded-cell .pl-5 > div:first-child button")
    await dialog()
    await choose(0)
    await fill(3, "dashboard")
    await fill(5, "api.test")
    await until(visible(".el-form-item__error"))
    assert.ok(await js("document.querySelector(" + JSON.stringify(submit) + ").disabled"))
    await take("rule-duplicate")
    await fill(3, "api")
    await choose(1, 1)
    await take("rule-add")
    await close()
    await count(rows, 3)
    assert.deepEqual((await events()).slice(-2), ["stopService", "start"])
    await hit(urls, 1)
    await open("https://api.test")
    await take("rule-list")
    await menu(true, 0, "rule-menu")
    await dialog()
    assert.ok(await js("document.querySelector(" + JSON.stringify(submit) + ").disabled"))
    await take("rule-edit")
    await fill(5, "api.test:8443")
    const before = (await events()).length
    await close()
    assert.deepEqual((await events()).slice(before), ["stopService", "start"])
    await menu(false, 1)
    await model("Cloudflare Tunnel visual fixture")
    await take("tunnel-log")
    await click(".host-vhost .nav .left")
    await count(".el-drawer", 0)
    await menu(true, 1)
    await until(visible(".el-message-box"))
    await take("rule-delete")
    await hit(".el-message-box button.el-button--primary")
    await count(rows, 2)
    assert.equal((await events()).length, before+2)
    await clickIcon("button.status.running")
    await count("button.status.start", 1)
    assert.equal((await events()).at(-1), "stopService")
    await menu(true, 1)
    await until(visible(".el-message-box"))
    await hit(".el-message-box button.el-button--primary")
    await count(rows, 1)
    await js("cloudflaredProbe.license.isActive=false")
    await count(".version-manager .el-button--warning", 1)
    await take("rule-empty")
    await click(".el-table__expanded-cell .pl-5 > div:first-child button")
    await dialog()
    await close(false)
    await menu(false, 2)
    await until(visible(".el-message-box"))
    await take("tunnel-delete")
    await hit(".el-message-box button.el-button--primary")
    await count(rows, 0)
    assert.equal(await js("cloudflaredProbe.saved.at(-1).length"), 0)
    assert.equal((await events()).filter(e=>e==="fetchAllZone").length, 1)
    assert.equal((await events()).length, await js("cloudflaredProbe.closed.length"))
    console.log("CLOUDFLARED_PASS " + [lang, theme, width, "25 frames"].join(" "))
  }
}
