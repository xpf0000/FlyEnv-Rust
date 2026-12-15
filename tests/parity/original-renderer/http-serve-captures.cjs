const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
module.exports = async ({root, w, js, until, wait}) => {
  const click = selector => js("document.querySelector(" + JSON.stringify(selector) + ").dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true}))")
  const at = selector => js(`(() => { const r = document.querySelector(${JSON.stringify(selector)}).getBoundingClientRect(); return [Math.round(r.x+r.width/2),Math.round(r.y+r.height/2)] })()`)
  const move = (x,y) => w.webContents.sendInputEvent({type:"mouseMove",x,y})
  const hover = async selector => move(...await at(selector))
  const shot = async (name, wExpected, hExpected) => {
    await wait(400)
    assert.deepEqual(await js("[innerWidth,innerHeight]"),[wExpected,hExpected])
    const meters = await js(`Object.fromEntries([
      ".aside",".main-right-panel",".el-radio-group",".el-radio-button__inner",".http-serve-list",".empty",".wapper",".wapper .icon",".wapper span",
      ".http-serve-item",".http-serve-item .left",".http-serve-item .top .name",".http-serve-item .value",".http-serve-item .bottom .name",".http-serve-item .status svg",".http-serve-item .del svg",".el-message-box",".el-message-box__btns",".host-url-qrcode",".host-url-canvas"
      ].map(selector=>[selector,[...document.querySelectorAll(selector)].filter(e=>e.getBoundingClientRect().width&&getComputedStyle(e).visibility==="visible").map(e=>{
        const {x,y,width,height}=e.getBoundingClientRect(), s=getComputedStyle(e)
        return {rect:[x,y,width,height], text:e.textContent.trim().slice(0,180), font:s.fontSize,color:s.color, bg:s.backgroundColor, border:s.borderTop, overflow:s.textOverflow}
      })]).filter(x=>x[1].length))`)
    const links = await js(`[...document.querySelectorAll(".bottom .url")].map(e=>[e.textContent.trim(),e.clientWidth,e.scrollWidth])`)
    console.log("HTTP_LAYOUT", JSON.stringify({name,meters,links, scale:await js("devicePixelRatio")}))
    fs.writeFileSync(path.join(root,"original-"+name+".png"),(await w.webContents.capturePage()).toPNG())
  }
  const load = async (width, height, lang, theme, fold) => {
    w.setContentSize(width,height)
    move(2,2)
    await w.loadFile(path.join(root,"capture-build/index.html"),{
      query: {lang,theme,fold:String(fold),module:"http-serve",elementPlusLocale:"flyenv"},
    })
    await until("window.httpProbe?.mounted && !!document.querySelector('.http-serve-list')")
  }
  for (const [width,height,lang,theme,fold] of [[1200,800,"en","light",false],[960,600,"zh","dark",false],[800,600,"en","light",true],[1519,934,"en","dark",false]]) {
    const prefix = width+"x"+height+"-"+lang+"-"+theme+(fold?"-fold":"")
    const capture = name => shot(prefix+"-"+name,width,height)
    await load(width,height,lang,theme,fold)
    await until("!!document.querySelector('.http-serve-list .empty .wapper')")
    await capture("empty")
    await js(`document.querySelector(".wapper").dispatchEvent(new DragEvent("dragenter",{bubbles:true}))`)
    await until("!!document.querySelector('.wapper.ondrop')")
    await capture("dragging")
    await js(`document.querySelector(".wapper").dispatchEvent(new DragEvent("dragleave",{bubbles:true}))`)
    await until("!document.querySelector('.wapper.ondrop')")
    await click(".http-serve-list .empty")
    assert.deepEqual(await js("httpProbe.actions"),[["pick",{properties:["openDirectory"]}]])
    await js("httpProbe.select(httpProbe.file)")
    await click(".el-radio-button__inner")
    await until("httpProbe.notices.length===1")
    await js("httpProbe.select(httpProbe.missing)")
    await click(".el-radio-button__inner")
    await until("httpProbe.actions.length===3")
    await js("httpProbe.select(httpProbe.path)")
    await click(".el-radio-button__inner")
    await until("document.querySelectorAll('.bottom .url').length===3 && !!document.querySelector('.status.running')")
    await capture("running")
    if (width === 1200) {
      await js("httpProbe.setVisible(false)")
      await until("!document.querySelector('.http-serve-list')")
      await js("httpProbe.setVisible(true)")
      await until("!!document.querySelector('.status.running')")
      assert.equal(await js("httpProbe.requests.length"),1)
      await capture("returning-running")
    }
    const directory = await js("httpProbe.path")
    assert.deepEqual(await js("httpProbe.requests"),[["app-http-serve-run",directory]])
    assert.deepEqual(await js("httpProbe.saves"),[[directory]])
    await click(".el-radio-button__inner")
    await until("httpProbe.actions.length===5")
    assert.equal(await js("httpProbe.requests.length"),1)
    await click(".top .value")
    await click(".bottom .url")
    assert.deepEqual(await js("httpProbe.actions.slice(-2)"),[["reveal",directory],["external","http://localhost:43120/"]])
    await hover(".bottom .url")
    await until("Array.from(document.querySelectorAll('.host-url-qrcode canvas')).some(e=>e.offsetWidth)")
    await capture("qr")
    await js("Array.from(document.querySelectorAll('.host-url-qrcode .tool svg')).find(e=>e.getBoundingClientRect().width).dispatchEvent(new MouseEvent('click',{bubbles:true}))")
    await until("httpProbe.actions.some(e=>e[0]==='revealPNG')")
    assert.deepEqual(await js("httpProbe.actions.slice(-3)"),[
      ["savePicker",{properties:["createDirectory","showOverwriteConfirmation"],defaultPath:"http://localhost:43120/.png"}],
      ["PNG","/private/tmp/FlyEnv Example/qr.png","iVBORw0KGgoAAAANSUhEUgAA"],
      ["revealPNG","/private/tmp/FlyEnv Example/qr.png"]
    ])
    move(2,2)
    await click(".status.running svg")
    await until("!!document.querySelector('.url.empty') && !document.querySelector('.status.running')")
    await capture("stopped")
    assert.deepEqual(await js("httpProbe.saves"),[[directory]])
    await load(width,height,lang,theme,fold)
    await until("!!document.querySelector('.http-serve-item') && !document.querySelector('.status.running')")
    assert.equal(await js("httpProbe.requests.length"),0)
    await capture("restored-stopped")
    await click(".status svg")
    await until("!!document.querySelector('.status.running')")
    await click(".del svg")
    await until("!!document.querySelector('.el-message-box__btns button')")
    await capture("remove-confirm")
    await click(".el-message-box__btns button")
    await until("!document.querySelector('.el-message-box__btns button')")
    assert.equal(await js("!!document.querySelector('.status.running')"),true)
    assert.equal(await js("httpProbe.requests.length"),1)
    await click(".del svg")
    await until("!!document.querySelector('.el-message-box__btns .el-button--primary')")
    await click(".el-message-box__btns .el-button--primary")
    await until("!document.querySelector('.el-message-box__btns button') && !!document.querySelector('.wapper')")
    await capture("removed")
    assert.deepEqual(await js("httpProbe.requests"), [["app-http-serve-run",directory],["app-http-serve-stop",directory],["app-http-serve-stop",directory]])
    assert.deepEqual(await js("httpProbe.saves"),[[]])
    if (width === 1200) {
      const triggerDrop = (keys) => js(`(() => {
        const keys = ${JSON.stringify(keys)}
        const pathFor = key => httpProbe[key]
        const event = new DragEvent("drop", {bubbles:true,cancelable:true})
        const fileFor = key => ({fixturePath:pathFor(key)})
        const itemFor = key => ({webkitGetAsEntry:()=>({isDirectory:key!=="file"})})
        Object.defineProperty(event, "dataTransfer", {value:{files:keys.map(fileFor),items:keys.map(itemFor)}})
        document.querySelector(".http-serve-list").dispatchEvent(event)
      })()`)
      await triggerDrop(["file", "path", "path"])
      await until("document.querySelectorAll('.http-serve-item').length===1")
      await triggerDrop(["file", "second"])
      await until("document.querySelectorAll('.http-serve-item .status.running').length===2")
      assert.deepEqual(await js("Array.from(document.querySelectorAll('.top .value'), span=>span.textContent.trim())"), [directory,await js("httpProbe.second")])
      assert.deepEqual(await js("httpProbe.state.httpServe.slice()"), [await js("httpProbe.second"),directory])
      await capture("multiple")
      await js("httpProbe.reset()")
      await js("httpProbe.select(null); document.querySelector('.el-radio-button input').focus()")
      const actionsBeforeKeys = await js("httpProbe.actions.length")
      const keyboard = async keyCode => {
        w.webContents.sendInputEvent({type:"keyDown",keyCode})
        w.webContents.sendInputEvent({type:"keyUp",keyCode})
        await wait(100)
        return await js("httpProbe.actions.length") - actionsBeforeKeys
      }
      const enter = await keyboard("Enter")
      const space = await keyboard("Space")
      console.log("HTTP_KEYBOARD", JSON.stringify({enter,spaceDelta:space-enter,focus:await js("document.activeElement?.type")}))
    }
    console.log("HTTP_OK",prefix,JSON.stringify(await js("({requests:httpProbe.requests,saves:httpProbe.saves,notices:httpProbe.notices})")))
  }
}
