const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
module.exports = async ({ root, w, js, until, wait }) => {
  const {before, saved: rows, main, aside, drawer, states, vhosts, locale, stopped, sslHelp, tomcatHelper} = JSON.parse(fs.readFileSync(path.join(root, "host-rows.json"), "utf8"))
  if (tomcatHelper) {
    // Real Tomcat/Edit.vue, no filesystem calls, no save. Capture the
    // editable fields as well as the automatic pair and disabled states.
    for (const [lang,theme,width] of [["en","light",1200], ["zh","dark",800]]) {
      w.setContentSize(width,800)
      const query = { lang, theme, tomcatHelper:"1", aside:"1", ...(width < 960 ? {narrow:"1"} : {}) }
      await w.loadFile(path.join(root,"capture-build","index.html"), {query})
      await until("document.querySelectorAll('.host-edit .ssl-switch').length === 2")
      await wait(550)
      for (const [state,index] of [["off",-1],["manual",1],["auto",2]]) {
        if (index >= 0) await js(`document.querySelectorAll(".host-edit .ssl-switch .el-switch")[${index}].click()`)
        await wait(420)
        await js(`(() => {
          const scroller = document.querySelector(".host-edit .main-wapper").parentElement.parentElement
          scroller.scrollTop = scroller.scrollHeight
        })()`)
        await wait(400)
        const info = await js(`(() => {
          const edit = document.querySelector(".host-edit")
          const box = e => {
            const {x,y,width,height} = e.getBoundingClientRect()
            return [x,y,width,height]
          }
          return {label:edit.querySelector(".nav").innerText, boxes:[
            ...Array.from(edit.querySelectorAll(".nav button, .port-set input, .ssl-switch .el-switch__core, .main:last-child .path-choose input"), box)
          ]}
        })()`)
        console.log("tomcat-helper", lang, state, JSON.stringify(info))
        fs.writeFileSync(path.join(root,"original-tomcat-"+lang+"-"+state+".png"),
          (await w.webContents.capturePage()).toPNG())
      }
    }
    return
  }
  if (sslHelp) {
    for (const [lang,theme,width] of [["en","light",1200], ["zh","dark",800]]) {
      w.setContentSize(width,800)
      const query = { lang, theme, edit:"1", aside:"1", ...(width < 960 ? {narrow:"1"} : {}) }
      await w.loadFile(path.join(root,"capture-build","index.html"), {query})
      await until("document.querySelector('.host-edit .ssl-switch .el-tooltip__trigger')")
      await wait(500)
      const hit = await js(`(() => {
        const icon = document.querySelector(".host-edit .ssl-switch .el-tooltip__trigger")
        const scroller = document.querySelector(".host-edit .main-wapper").parentElement.parentElement
        scroller.scrollTop += icon.getBoundingClientRect().top - 383
        const r = icon.getBoundingClientRect()
        return {x:Math.round(r.x+r.width/2), y:Math.round(r.y+r.height/2)}
      })()`)
      await wait(350)
      const shot = async name => fs.writeFileSync(path.join(root,"original-ssl-"+lang+"-"+name+".png"),
        (await w.webContents.capturePage()).toPNG())
      await shot("editor")
      w.webContents.sendInputEvent({type:"mouseMove",...hit})
      await until("Array.from(document.querySelectorAll('.el-popover pre')).some(e=>e.offsetHeight && e.textContent.includes('FlyEnv-Root-CA'))")
      await wait(450)
      const info = await js(`(() => {
        const bubble = Array.from(document.querySelectorAll('.el-popover')).find(e=>e.offsetHeight && e.querySelector('pre'))
        const bounds = el => {
          const r = el.getBoundingClientRect(), s = getComputedStyle(el)
          return [r.x,r.y,r.width,r.height,s.fontSize,s.fontFamily,s.lineHeight,s.padding]
        }
        return {box:bounds(bubble), side:bubble.dataset.popperPlacement,
          title:bounds(bubble.querySelector('.el-popover__title')), body:bounds(bubble.querySelector('pre')),
          label: Array.from(bubble.querySelectorAll('button'), e=>e.innerText.trim()),
          buttons:Array.from(bubble.querySelectorAll('button'), bounds),
          ssl:Array.from(document.querySelectorAll('.host-edit .ssl-switch, .host-edit .ssl-switch .el-tooltip__trigger'), bounds)}
      })()`)
      console.log("SSL help",lang,JSON.stringify(info))
      assert.equal(Math.round(info.box[2]),480)
      assert.ok(info.side.startsWith("top"))
      assert.deepEqual(info.label,lang==="zh"?["复制命令","显示文件"]:["Copy Command","Show File"])
      await shot("help")
    }
    return
  }
  if (stopped) {
    const lang = locale.startsWith("zh") ? "zh" : "en"
    const theme = lang === "zh" ? "dark" : "light"
    w.setContentSize(1200, 800)
    await w.loadFile(path.join(root, "capture-build", "index.html"), {query:{lang, theme, aside:"1"}})
    await until("document.querySelectorAll('.el-table__row').length === 2")
    await wait(350)
    const table = await js(`[...document.querySelectorAll(".el-table__header tr,.el-table__row")].map(e=>{
      const {y,bottom}=e.getBoundingClientRect()
      return [e.innerText,y,bottom]
    })`)
    assert.equal(table.length, 3)
    assert.ok(Math.abs(table[1][1]-table[0][2])<=1)
    for (const row of rows) assert.ok(table.some(([text])=>text.includes(row.name)))
    console.log(lang, "stopped servers", table)
    fs.writeFileSync(path.join(root, "original-apache-host-"+lang+"-stopped.png"), (await w.webContents.capturePage()).toPNG())
    return
  }
  if (vhosts) {
    for (const [lang,theme,width] of [["en","light",1200], ["zh","dark",800]]) {
      if (locale && !locale.startsWith(lang)) continue
      w.setContentSize(width,800)
      for (const vhost of Object.keys(vhosts)) {
        const query = {lang, theme, vhost, aside: "1", ...(width < 960 ? {narrow: "1"} : {})}
        await w.loadFile(path.join(root,"capture-build","index.html"), {query})
        await until("document.querySelector('.host-vhost .monaco-editor .view-line')")
        await wait(650)
        const rects = await js('[".host-vhost",".host-vhost .nav",".host-vhost .main-wapper",".host-vhost .tool",".host-vhost .tool button"].map(s=>{const r=document.querySelector(s).getBoundingClientRect();return [r.x,r.y,r.width,r.height]})')
        assert.deepEqual(rects.slice(0,4).map(r=>r.map(Math.round)), [
          [width/4,0,width*.75,800],[width/4,0,width*.75,55],
          [width/4,55,width*.75,685],[width/4,740,width*.75,60]])
        assert.equal(await js("document.querySelectorAll('.host-vhost .tool button').length"),2)
        assert.equal(await js("document.querySelector('.host-vhost .nav .left > span.ml-3').innerText.trim()"),
          lang === "zh" ? "Vhost配置文件" : "Vhost Config File")
        console.log(lang,vhost,JSON.stringify(rects))
        fs.writeFileSync(path.join(root,"original-vhost-"+lang+"-"+vhost+".png"), (await w.webContents.capturePage()).toPNG())
      }
    }
    return
  }
  const edited = rows.find(row => row.name === "renamed.test")
  assert.equal(before.find(row => row.name === "first.test").id, edited.id)
  assert.equal(rows.length, 2)
  assert.equal(rows[0].root, rows[1].root)
  assert.ok(edited.useSSL && edited.port.apache && edited.port.apache_ssl)
  const options = drawer ? {lang:drawer.lang, theme:drawer.theme, aside:"1", ...(drawer.width < 960 ? {narrow:"1"} : {})} : {}
  w.setContentSize(drawer?.width ?? 1200, 800)
  const capture = async name => {
    await wait(350)
    fs.writeFileSync(path.join(root, "original-apache-host-" + name + ".png"), (await w.webContents.capturePage()).toPNG())
  }
  if (states) {
    const bounds = selector => js(`[...document.querySelectorAll('${selector}')].map(e=>{
        const {x,y,width,height}=e.getBoundingClientRect()
        return [e.innerText || e.value, x,y,width,height]
      })`)
    for (const [lang, theme] of [["en","light"], ["zh","dark"]]) {
      const load = state => w.loadFile(path.join(root, "capture-build", "index.html"), {query:{lang, theme, ...state}})
      w.setContentSize(1200, 800)
      await load({empty:"1"})
      await until("document.querySelector('.el-table__empty-text')")
      await capture(lang+"-empty")
      console.log("empty", lang, await bounds(".el-table__empty-text"))
      await load({})
      await until("document.querySelectorAll('.el-table__row').length === 2")
      await js("(() => {const e=document.querySelector('.name-cell input');e.value='no-match';e.dispatchEvent(new Event('input',{bubbles:true}))})()")
      await until("document.querySelector('.el-table__empty-text')")
      await capture(lang+"-no-match")
      await load({enabled:"1"})
      await until("document.querySelectorAll('.top-tab .el-switch.is-checked').length===2")
      await capture(lang+"-enabled")
      console.log("enabled", lang, await bounds(".top-tab .el-switch"))
      w.setContentSize(800,800)
      await load({enabled:"1",narrow:"1"})
      await until("document.querySelectorAll('.top-tab .el-switch.is-checked').length===2")
      await capture(lang+"-enabled-narrow")
      w.setContentSize(1200, 800)
      await load({links:"1"})
      await until("document.querySelectorAll('.host-link input').length===8")
      await capture(lang+"-links")
      console.log("links", lang, await bounds(".host-link-dialog,.host-link-dialog .el-dialog__title,.host-link input,.host-link button"))
    }
    return
  }
  if (aside) {
    for (const [lang, theme] of [["en","light"], ["zh","dark"]]) {
      await w.loadFile(path.join(root, "capture-build", "index.html"), {query: {lang, theme, aside: "1"}})
      await until("document.querySelectorAll('.el-table__row').length === 2 && !!document.querySelector('.host-title')")
      const active = await js("document.querySelector('.host-title').closest('li').outerHTML")
      assert.ok(active.includes(" active") && active.includes("<use"), active)
      await capture(lang+"-aside")
      console.log(lang, "selected Host/aside.vue", await js(`[".active", ".active .icon-block", ".active svg", ".active .host-title"].map(s => document.querySelector(".aside "+s).getBoundingClientRect().toJSON())`))
    }
    return
  }
  await w.loadFile(path.join(root, "capture-build", "index.html"), { query: options })
  await until("document.querySelectorAll('.el-table__row').length === 2")
  for (const row of (drawer ? before : rows)) assert.ok((await js("document.body.innerText")).includes(row.name))
  await capture("sites")
  if (main) {
    const load = async query => {
      await w.loadFile(path.join(root, "capture-build", "index.html"), { query })
      await until("document.querySelectorAll('.el-table__row').length === 2")
    }
    for (const [lang, theme] of [["en","light"], ["zh","dark"]]) {
      w.setContentSize(1200, 800)
      await load({lang, theme})
      await capture(lang+"-list")
      await js("document.querySelector('.el-table__row .right').dispatchEvent(new MouseEvent('mouseenter'))")
      await until("[...document.querySelectorAll('.host-list-menu')].some(e=>e.clientHeight>0)")
      await capture(lang+"-actions")
      await load({lang,theme})
      await js("document.querySelector('.top-tab .el-button-group .el-dropdown button').click()")
      await until("[...document.querySelectorAll('.el-dropdown-menu')].some(e=>e.clientHeight>0)")
      await capture(lang+"-more")
      await load({lang,theme})
      await js("(() => {const input = document.querySelector('.name-cell input'); input.value='renamed'; input.dispatchEvent(new Event('input',{bubbles:true}))})()")
      await until("document.querySelectorAll('.el-table__row').length === 1")
      await capture(lang+"-filtered")
      w.setContentSize(800, 800)
      await load({lang,theme,narrow:"1"})
      await capture(lang+"-narrow")
    }
    console.log("Real Host components rendered at 1200 and 800 with folded and expanded sidebar geometry")
    return
  }
  await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { ...options, edit: "add" } })
  await until("document.querySelector('.host-edit input')")
  await capture("add")
  await w.loadFile(path.join(root, "capture-build", "index.html"), { query: { ...options, edit: "1" } })
  await until("document.querySelector('.host-edit input')?.value === 'first.test'")
  assert.ok((await js("document.querySelector('.el-table__body-wrapper').innerText")).includes("first.test"))
  const fill = async (selector, value) => js(`(() => {
    const input = document.querySelector(${JSON.stringify(selector)})
    input.value = ${JSON.stringify(value)}
    input.dispatchEvent(new Event("input", {bubbles:true}))
    input.dispatchEvent(new Event("change", {bubbles:true}))
  })()`)
  await fill(".host-edit input", edited.name)
  await fill(".host-edit textarea", edited.alias)
  const values = await js("Array.from(document.querySelectorAll('.host-edit input,.host-edit textarea'), e=>e.value)")
  for (const value of [edited.root, edited.alias, edited.port.apache, edited.port.apache_ssl]) assert.ok(values.includes(String(value)), String(value))
  await js("document.querySelector('.host-edit textarea').closest('.main').querySelectorAll('input')[1].focus()")
  await capture("edit")
  await js(`Array.from(document.querySelectorAll(".host-edit input")).find(e=>e.value===${JSON.stringify(String(edited.port.apache))}).scrollIntoView({block:"start"})`)
  await capture("ports")
  await js("document.querySelector('.host-edit .main-wapper').parentElement.parentElement.scrollTop=9999")
  await capture("rewrite")
  if (drawer) {
    await js("Array.from(document.querySelectorAll('.host-edit .plant-title')).at(-1).querySelector('button').click()")
    await until("Array.from(document.querySelectorAll('.host-edit input')).some(i => i.value === 'http://127.0.0.1:3000')")
    await js("document.querySelector('.host-edit .main-wapper').parentElement.parentElement.scrollTop=9999")
    await capture("proxy")
  }
  console.log("Two real registrations, common root, alias and distinct Apache HTTP/TLS values matched")
}
