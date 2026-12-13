const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const click = (selector, i = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + i + "].click()")
  const input = async (selector, value) => {
    await js(`(() => { const field=document.querySelector(${JSON.stringify(selector)})
      field.value=${JSON.stringify(value)}
      field.dispatchEvent(new Event('input',{bubbles:true}))
    })()`)
    await wait(200)
  }
  const shot = async (name) => {
    await wait(480)
    const boxes =
      await js(`[...document.querySelectorAll(".el-drawer,.php-extensions .nav,.php-extensions .el-radio-group,.php-extensions .main-wapper,.el-drawer .el-card,.el-drawer .el-card__header,.el-drawer .el-input,.el-drawer th,.el-drawer tbody tr:nth-child(-n+3),.el-drawer tbody tr:first-child td,.el-drawer tbody tr:first-child .el-button,.el-drawer .nav .el-button,.el-message-box,.el-message-box__errormsg")].filter(e=>e.offsetWidth&&getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,70),x,y,width,height,s.fontSize,s.lineHeight,s.color]
    })`)
    if (name.includes("-port-")) {
      boxes.push(...await js(`[...document.querySelectorAll(".php-extensions .xterm,.php-extensions .xterm-screen,.php-extensions .el-card__footer,.php-extensions .el-card__footer button")].map(e=>{
        const {x,y,width,height}=e.getBoundingClientRect()
        return [e.classList[0],e.innerText.trim(),x,y,width,height,getComputedStyle(e).backgroundColor]
      })`))
    }
    console.log(name, JSON.stringify(boxes))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const menu = ".el-table__row td:last-child .status"
  const open = async (fpm = false) => {
    const [x, y] = await js(`(()=>{const r=document.querySelector("${menu}").getBoundingClientRect()
      return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]})()`)
    w.webContents.sendInputEvent({ type: "mouseMove", x, y })
    await until("[...document.querySelectorAll('.host-list-menu')].some(e=>e.offsetWidth)")
    await js("[...document.querySelectorAll('.host-list-menu li')].filter(e=>e.offsetWidth)[" + (fpm ? 7 : 4) + "].click()")
    w.webContents.sendInputEvent({ type: "mouseMove", x: 2, y: 2 })
    await until("document.querySelector('.el-drawer tbody tr')?.offsetWidth")
    await wait(550)
  }
  const rows = () => js("[...document.querySelectorAll('.el-drawer tbody tr')].map(e=>e.innerText.trim())")
  const close = async () => {
    await click(".el-drawer .nav .left")
    await until("!document.querySelector('.el-drawer')")
  }
  const search = ".php-extensions thead input"
  const tab = ".php-extensions .el-radio-button"
  const refresh = ".php-extensions .el-card__header .el-button"
  const port = async (prefix, lang) => {
    const footer = ".php-extensions .el-card__footer button"
    const action = () => js("document.querySelector('" + footer + "').innerText.trim()")
    const disabled = () => js("document.querySelector('" + refresh + "').disabled")
    const cancel = lang === "en" ? "Cancel" : "取消"
    const ok = lang === "en" ? "OK" : "确定"
    const install = async name => {
      await input(search, name)
      assert.deepEqual(await rows(), [name])
      await click(".php-extensions tbody tr .el-button")
      await until("document.querySelector('.php-extensions .xterm-screen')?.offsetWidth")
      assert.equal(await action(), cancel)
      assert.ok(await disabled())
    }
    await until("!document.querySelector('.el-message')")
    await js("startPortFixture();true")
    await install("apcu")
    await click(tab)
    await until("document.querySelectorAll('.php-extensions tbody tr').length===16")
    assert.equal(await js("document.querySelectorAll('.php-extensions .xterm,.php-extensions .el-card__footer button').length"), 0)
    assert.equal((await rows()).length, 16)
    assert.equal(await disabled(), false)
    await click(tab, 1)
    await until("document.querySelector('.php-extensions .xterm-screen')?.innerText.includes('Installing php84-apcu')")
    await shot(prefix + "-running")
    assert.equal(await action(), cancel)
    assert.ok(await disabled())
    assert.equal(await js("record.terminal.filter(s=>s==='NodePty:init').length"), 1)
    assert.equal(await js("record.terminal.filter(s=>s==='NodePty:exec').length"), 1)
    assert.equal(await js("record.terminal.includes('destroy')"), false)
    assert.equal(await js("record.queries"), 1)
    await js("completePort()")
    await until("record.queries===2 && record.listings===2")
    assert.deepEqual(await js("record.ini"), [["php84-apcu", "/opt/local/sbin/php-fpm84"]])
    assert.equal(await action(), cancel)
    await js("acknowledgeIni()")
    await until("document.querySelector('" + footer + "').innerText.trim()==='" + ok + "'")
    await until("document.querySelector('.php-extensions .xterm-screen')?.innerText.includes('Activating php84-apcu')")
    await shot(prefix + "-finished")
    assert.ok(await disabled())
    await click(footer)
    await until("document.querySelectorAll('.php-extensions tbody tr').length===5")
    assert.equal(await js("document.querySelectorAll('.php-extensions tbody tr:first-child .el-button').length"), 2)
    assert.ok((await rows())[0].startsWith("apcu"))
    assert.equal(await js("record.terminal.at(-1)"), "destroy")
    assert.equal(await disabled(), false)
    await install("yaml")
    await click(footer)
    await until("!document.querySelector('.php-extensions .xterm,.php-extensions .el-card__footer button')")
    assert.deepEqual(await js("record.terminal.slice(-2)"), ["NodePty:stop", "destroy"])
    // The original stop acknowledgement also resolves send(). Record that
    // behavior without allowing it to touch PHP or an actual ini.
    assert.deepEqual(await js("record.ini[1]"), ["php84-yaml", "/opt/local/sbin/php-fpm84"])
    assert.equal(await js("record.loaded.length"), 1)
  }
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    w.setContentSize(width, 800)
    for (const origin of ["static", "brew", "port", "custom"]) {
      const prefix = lang + "-php-extension-" + origin
      await w.loadFile(path.join(root, "capture-build/index.html"), {
        query: { module: "composer", lang, theme, origin },
      })
      await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===5")
      await click(".soft-index-panel>.el-radio-group .el-radio-button", 1)
      await until("document.querySelectorAll('.el-table__row').length===2")
      await open()
      assert.equal(await js("document.querySelectorAll('.php-extensions .el-radio-button').length"), origin === "static" ? 1 : 2)
      assert.equal((await rows()).length, 16)
      assert.equal(await js("record.loaded.length"), 1)
      if (origin === "static") {
        await shot(prefix)
        assert.ok(await js("document.querySelector('.php-extensions .nav button:last-child').disabled"))
        await input(search, "  ZenD ")
        assert.deepEqual(await rows(), ["zend opcache"])
        await shot(prefix + "-search")
        await input(search, "curl-wide")
        assert.deepEqual(await rows(), [])
        await input(search, "")
        await js("window.failRefresh=true")
        await click(refresh)
        await until("document.querySelector('.php-extensions .el-alert')?.innerText.includes('PHP process failed')")
        assert.equal((await rows()).length, 16)
        await shot(prefix + "-error")
        await js("window.failRefresh=false")
        await click(refresh)
        await until("!document.querySelector('.php-extensions .el-alert')")
        await click(".php-extensions .nav .el-button")
        await until("document.querySelectorAll('.el-drawer').length===2 && visibleEditorValues().length")
        await shot(prefix + "-ini")
        await click(".host-vhost .nav .left")
        await until("document.querySelectorAll('.el-drawer').length===1")
        await close()
        await js("showFpm(true)")
        await until("document.querySelectorAll('.soft-index-panel>.el-radio-group .el-radio-button').length===2")
        await open(true)
        assert.equal(await js("record.loaded.length"), 3)
      } else {
        await click(".php-extensions .nav .el-button", 1)
        assert.equal(await js("record.opened"), "/private/tmp/flyenv-php/libs/" + origin)
        await click(tab, 1)
        await wait(500)
        if (origin === "custom") {
          assert.deepEqual(await rows(), [])
        } else {
          assert.equal((await rows()).length, 5)
          assert.ok((await rows())[0].startsWith("redis"))
          if (origin === "brew") {
            assert.equal(await js("document.querySelectorAll('.php-extensions tbody tr:first-child .el-button').length"), 4)
            assert.equal(await js("record.metadata[0][1]"), "extensions:/visual/Cellar/php/8.4.23/sbin/php-fpm")
            assert.equal(await js("record.metadata[0][2]"), true)
          }
          await shot(prefix)
          await input(search, " XDEBUG-wide ")
          assert.equal((await rows()).length, 1)
          await click(".php-extensions tbody tr .el-button")
          assert.equal(await js("window.copied"), "zend_extension=xdebug.so")
          await click(".php-extensions tbody tr .el-button", 1)
          assert.ok(await js("window.copied.includes('FlyEnv-xdebug-ini-begin')"))
          if (origin === "port") await port(prefix, lang)
        }
      }
      assert.deepEqual(await js("record.actions"), [])
      console.log("PASS", prefix, await js("JSON.stringify(record)"))
    }
  }
}
