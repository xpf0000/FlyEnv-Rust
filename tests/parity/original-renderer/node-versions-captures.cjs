const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({ root, w, js, until, wait }) => {
  const tabs = ".soft-index-panel>.el-radio-group .el-radio-button"
  const tools = ".version-manager .card-header .el-radio-button"
  const refresh = ".version-manager .card-header button"
  const row = ".el-table-v2__row"
  const actions = row + " .el-table-v2__row-cell:last-child button"
  const installBy = ".el-form .el-radio-button"
  const footer = ".version-manager .el-card__footer button"
  const click = (selector, index = 0) =>
    js("document.querySelectorAll(" + JSON.stringify(selector) + ")[" + index + "].click()")
  const ready = count => until("document.querySelectorAll('" + row + "').length===" + count)
  const versions = () => js("[...document.querySelectorAll('" + row + "')].map(e=>e.firstElementChild.innerText.trim())")
  const move = (x, y) => w.webContents.sendInputEvent({ type: "mouseMove", x, y })
  const shot = async name => {
    await wait(380)
    const dimensions = await js(`[...document.querySelectorAll(".el-radio-button,.version-manager,.card-header,.card-header button,.el-table-v2__header-cell,.el-table-v2__row,.el-table-v2__row:first-child .el-table-v2__row-cell,.el-table-v2__row:first-child span,.el-input,.el-progress,.app-html-block,.el-form-item__label,.el-form button,.xterm,.el-card__footer,.el-card__footer button,.el-popper,.el-message")].filter(e=>e.offsetWidth&&getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.classList[0]||e.localName,e.innerText.trim().slice(0,80),x,y,width,height,s.fontSize,s.color,s.backgroundColor]
    })`)
    console.log(name, JSON.stringify(dimensions))
    fs.writeFileSync(path.join(root, "original-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  const search = async value => {
    await js(`(() => {
      const field=document.querySelector(".version-manager .el-input input")
      field.focus()
      field.value=${JSON.stringify(value)}
      field.dispatchEvent(new Event("input",{bubbles:true}))
    })()`)
  }
  const hover = async index => {
    const [x,y] = await js(`(() => {
      const r=document.querySelectorAll("${row}")[${index}].querySelector("span").getBoundingClientRect()
      return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)]
    })()`)
    move(x,y)
    await wait(740)
  }
  const closeMessage = async () => {
    await js("document.querySelectorAll('.el-message__closeBtn').forEach(el=>el.click())")
    await until("!document.querySelector('.el-message')")
  }
  const footerText = text => until("document.querySelector('" + footer + "')?.innerText.trim()===" + JSON.stringify(text))
  const lastCommand = () => js("record.commands.at(-1).slice(1)")
  for (const [width, lang, theme] of [[1200, "en", "light"], [900, "zh", "dark"]]) {
    const prefix = lang + "-node-versions"
    const cancel = lang === "en" ? "Cancel" : "取消"
    const ok = lang === "en" ? "OK" : "确定"
    w.setContentSize(width, 800)
    move(2,2)
    await w.loadFile(path.join(root, "capture-build/index.html"), { query: {module:"composer",lang,theme} })
    await until("document.querySelectorAll('" + tabs + "').length===5")
    await click(tabs, 2)
    await ready(6)
    assert.deepEqual(await versions(), ["24.14.0","22.14.0","25.8.0","20.18.1","18.20.8","16.20.2"])
    const ttl = await js("JSON.parse(localStorage.getItem('fetchVerion-nodejs-all')).expire-Math.round(Date.now()/1000)")
    assert(Math.abs(ttl-3600)<=2)
    await shot(prefix)
    await hover(1)
    await shot(prefix + "-hover")
    await click(row + " .el-table-v2__row-cell:first-child span", 1)
    assert.equal(await js("window.copied"), 'export PATH="/private/tmp/node-versions/app/nodejs/22.14.0/bin:$PATH"')
    move(2,2)
    await closeMessage()
    await click(row + " .current-set")
    await until("record.paths.length===1")
    assert.equal(await js("record.paths[0][1].bin"), "/private/tmp/node-versions/app/nodejs/v22.14.0/bin/node")
    await search("v20.18.1")
    await ready(1)
    assert.deepEqual(await versions(), ["20.18.1"])
    await shot(prefix + "-search")
    await search("")
    await ready(6)
    await click(actions,2)
    await until("!!document.querySelector('.el-progress')")
    await shot(prefix + "-progress")
    await js("complete({code:1,msg:'Download failed'})")
    await until("!!document.querySelector('.el-message--error')")
    await shot(prefix + "-failed")
    await closeMessage()
    await click(actions,2)
    await js("complete({code:0,data:{versions:['25.8.0','24.14.0','22.14.0'],current:'22.14.0',setEnv:true}})")
    await until("record.paths.length===2 && record.scans===1")
    await closeMessage()
    await click(actions,1)
    assert.deepEqual(await js("record.requests.at(-1)"),["installOrUninstall","default","uninstall","22.14.0"])
    await js("complete({code:0,data:{versions:['24.14.0'],current:'24.14.0'}})")
    await until("record.scans===2")
    await closeMessage()
    await click(refresh)
    await ready(6)
    for (const [i,id] of [[1,"fnm"],[2,"nvm"]]) {
      const base = prefix + "-" + id
      await click(tools,i)
      await until("document.querySelectorAll('" + installBy + "').length===3")
      await shot(base + "-missing")
      // The sandbox prevents inline JS. Verify the renderer target without navigating.
      const url = id === "fnm" ? "https://github.com/Schniz/fnm" : "https://github.com/nvm-sh/nvm"
      assert.equal(await js("document.querySelector('.app-html-block a').getAttribute('onclick')"), "openUrl('" + url + "')")
      await click(".el-form button")
      await footerText(cancel)
      assert.equal(await js("document.querySelector('" + refresh + "').disabled"),true)
      await shot(base + "-installer")
      assert.match((await lastCommand())[0].at(-1), /curl .*install.*\| bash/)
      await click(footer)
      await until("!!document.querySelector('.el-form')")
      await click(installBy,1)
      await click(".el-form button")
      await footerText(cancel)
      assert.equal((await lastCommand())[0].at(-1),"brew install --verbose " + id)
      await click(footer)
      await until("!!document.querySelector('.el-form')")
      await click(installBy,2)
      await click(".el-form button")
      await footerText(cancel)
      assert.equal((await lastCommand())[0].at(-1),"sudo -S port install -v " + id)
      await js("fixture.installed." + id + "=true; finish()")
      await footerText(ok)
      await click(footer)
      await ready(8)
      const local = id === "fnm" ? ["22.14.0","20.18.1"] : ["18.20.8","16.20.2"]
      assert.deepEqual((await versions()).slice(0,2), local)
      await shot(base)
      const target = id === "fnm" ? 1 : 0
      await hover(target)
      await shot(base + "-hover")
      await click(row + " .el-table-v2__row-cell:first-child span",target)
      assert.equal(await js("window.copied"),id+" use "+local[target])
      move(2,2)
      await closeMessage()
      await click(row + " .current-set")
      await footerText(cancel)
      const switchTo = (id === "fnm" ? "fnm default " : "nvm alias default ") + local[target]
      assert.equal((await lastCommand())[0].at(-1), switchTo)
      const initial = await js("record.commands.length")
      await click(tools,0)
      await ready(6)
      await click(tools,i)
      await footerText(cancel)
      assert.equal(await js("record.commands.length"),initial)
      await shot(base + "-running")
      await js("finish()")
      await footerText(ok)
      await shot(base + "-finished")
      await click(footer)
      await ready(8)
      for (const [index,action,version] of [[2,"install","25.8.0"],[target,"uninstall",local[target]]]) {
        await click(actions,index)
        await footerText(cancel)
        const [commands,single,report] = await lastCommand()
        assert.deepEqual([single,report],[false,false])
        assert.equal(commands[0],'export https_proxy="http://127.0.0.1:3128"')
        assert.equal(commands[1],"unset PREFIX")
        assert.equal(commands.at(-1),id+" "+action+" "+version)
        await js("finish()")
        await footerText(ok)
        await click(footer)
        await ready(8)
      }
      await click(refresh)
      await ready(8)
    }
    assert.equal(await js("record.requests.filter(a=>a[0]==='allVersion').length"),1)
    assert.equal(await js("record.scans"),6)
    assert.equal(await js("record.stops.length"),4)
    assert.equal(await js("record.tools.at(-1)"),"nvm")
    console.log("PASS", lang, JSON.stringify(await js("record")))
  }
}
