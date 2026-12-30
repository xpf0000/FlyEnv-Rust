const fs = require("node:fs")
const path = require("node:path")
const assert = require("node:assert/strict")
module.exports = async ({root,w,js,until,wait}) => {
  const modes = [[1200,800,"light","en"],[800,640,"dark","zh"],[1519,934,"light","en"]]
  for (const os of ["macos","linux","windows"]) for (const [width,height,theme,lang] of modes) {
    w.setContentSize(width,height)
    await w.loadFile(path.join(root,"capture-build/index.html"),{query:{tool:"PortKill",width:String(width),theme,lang,os}})
    await until("!!document.querySelector('.port-kill .el-autocomplete input')")
    const click=selector=>js("document.querySelector("+JSON.stringify(selector)+").click()")
    async function capture(state) {
      await wait(480)
      const metrics=await js(`JSON.stringify(Object.fromEntries([".port-kill",".port-kill .nav",".port-kill .el-autocomplete",
        ".port-kill .el-input-group__append",".port-kill .btn-cell",".port-kill .btn-cell > button",
        ".port-kill .el-card",".port-kill .el-table th",".port-kill tr.el-table__row",".el-message-box",
        ".el-message-box__btns button",".el-autocomplete__popper",".el-autocomplete-suggestion li",
        ".app-xterm-exec-dialog",".app-xterm-exec-dialog .el-dialog__body > div",".dialog-footer button"].map(key=>{
          const element=document.querySelector(key)
          if(!element) return [key,null]
          const {x,y,width,height}=element.getBoundingClientRect()
          return [key,[x,y,width,height,getComputedStyle(element).backgroundColor]]
        })))`)
      console.log(os,width,state,metrics)
      fs.writeFileSync(path.join(root,`original-port-kill-${os}-${width}-${state}.png`),(await w.webContents.capturePage()).toPNG())
    }
    await capture("empty")
    await js(`(() => { const input=document.querySelector(".port-kill input")
      input.focus();input.value="8133";input.dispatchEvent(new Event("input",{bubbles:true}))
      })()`)
    await until("!!document.querySelector('.el-autocomplete-suggestion li')")
    assert.deepEqual(await js("Array.from(document.querySelectorAll('.el-autocomplete-suggestion li'),item=>item.textContent)"),["8133","81"])
    await capture("history")
    for (const type of ["mouseDown","mouseUp"]) w.webContents.sendInputEvent({type,x:width-80,y:115,button:"left",clickCount:1})
    await js(`(() => { const input=document.querySelector(".port-kill input")
      if(document.activeElement===input) input.blur()
      if(!document.querySelector(".port-kill tr.el-table__row")) input.dispatchEvent(new Event("change",{bubbles:true})) })()`)
    await until("document.querySelectorAll('.port-kill tr.el-table__row').length===3")
    await click(".port-kill tr.el-table__row .el-checkbox__inner")
    await until("Array.from(document.querySelectorAll('.port-kill tr.el-table__row .el-checkbox.is-checked')).filter(e=>e.offsetHeight>0).length===2")
    await until("!document.querySelector('.el-autocomplete-suggestion')?.offsetHeight")
    const sudo=await js("!!document.querySelector('.port-kill .btn-cell .el-checkbox')")
    assert.equal(sudo,os!=="windows")
    if(sudo) await click(".port-kill .btn-cell .el-checkbox__inner")
    await capture("selected")
    await click(".port-kill .el-table__expand-icon")
    await until("Array.from(document.querySelectorAll('.port-kill tr.el-table__row .el-checkbox.is-checked')).filter(e=>e.offsetHeight>0).length===1")
    await capture("collapsed")
    await click(".port-kill .el-table__expand-icon")
    await until("Array.from(document.querySelectorAll('.port-kill tr.el-table__row .el-checkbox.is-checked')).filter(e=>e.offsetHeight>0).length===2")
    for (const [state,n] of [["confirm",1],["confirm-all",2]]) {
      await click(`.port-kill .btn-cell > button:nth-child(${n})`)
      await until("!!document.querySelector('.el-message-box')")
      await capture(state)
      await click(".el-message-box__btns button")
      await until("!document.querySelector('.el-message-box')")
    }
    if (sudo) {
      await click(".port-kill .btn-cell > button")
      await until("!!document.querySelector('.el-message-box__btns button.el-button--primary')")
      await click(".el-message-box__btns button.el-button--primary")
      await until("!!document.querySelector('.app-xterm-exec-dialog .dialog-footer button')")
      await capture("sudo")
      await js("window.finishTerminal()")
      await capture("success")
    }
  }
}
