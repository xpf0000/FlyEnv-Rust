const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({root,w,js,until,wait}) => {
  const button = ".card-header .left button"
  const trigger = (selector,index=0,type="click") =>
    js(`document.querySelectorAll("${selector}")[${index}].dispatchEvent(new MouseEvent("${type}",{bubbles:true}))`)
  const choose = async (selector,index,response) => {
    await js("record.next = " + JSON.stringify(response))
    await trigger(selector,index)
    await wait(70)
    assert.deepEqual(await js("record.choices.at(-1)"),{properties:["openDirectory","createDirectory","showHiddenFiles"]})
  }
  const add = ".custom-path .add", edit = ".custom-path .choose"
  const paths = () => js("[...document.querySelectorAll('.custom-path input')].map(e=>e.value)")
  const shot = async name => {
    await wait(390)
    const boxes = await js(`[...document.querySelectorAll(".card-header,.card-header .el-button,.card-header .el-button svg,.el-popover,.custom-path,.custom-path .el-dialog__header,.custom-path .el-dialog__headerbtn,.custom-path .el-dialog__title,.custom-path .el-dialog__body,.custom-path .main-wapper,.custom-path .plant-title,.custom-path .add,.custom-path .main,.custom-path .path-choose,.custom-path input,.custom-path .icon-block,.custom-path .choose,.el-loading-mask,.el-table__row")].filter(e=>e.getBoundingClientRect().width && getComputedStyle(e).visibility!=="hidden").map(e=>{
      const {x,y,width,height}=e.getBoundingClientRect()
      const s=getComputedStyle(e)
      return [e.getAttribute("class"),e.value || e.innerText?.trim().slice(0,120),x,y,width,height,s.fontSize,s.lineHeight,s.color,s.backgroundColor,s.borderBottom,s.padding]
    })`)
    console.log(name,JSON.stringify(boxes))
    fs.writeFileSync(path.join(root,"original-custom-path-"+name+".png"),(await w.webContents.capturePage()).toPNG())
  }
  const open = async () => {
    await trigger(button)
    await until("document.querySelector('.custom-path .add')?.getBoundingClientRect().width")
    await wait(360)
    assert.equal(await js("document.querySelector('.custom-path').getBoundingClientRect().width"),500)
    assert.equal(await js("!!document.querySelector('.custom-path .el-dialog__footer')"),false)
    assert.equal(await js("[...document.querySelectorAll('.custom-path input')].every(e=>e.readOnly)"),true)
  }
  const close = async (escape=false) => {
    if (escape) w.webContents.sendInputEvent({type:"keyDown",keyCode:"Escape"})
    else await trigger(".custom-path .el-dialog__headerbtn")
    await until("!document.querySelector('.custom-path')")
    await wait(90)
  }
  const a = "/Volumes/Dev Tools/已安装"
  const b = "/Users/fixture/Runtime"
  const c = "/Users/fixture/New SDK"
  for (const [flag,lang,theme,width] of [["nginx","en","light",1200],["composer","zh","dark",900]]) {
    const service = flag==="nginx"
    const dirs = service ? null : [a,b]
    w.setContentSize(width,800)
    await w.loadFile(path.join(root,"capture-build/index.html"),{query:{flag,lang,theme,module:"composer",dirs:JSON.stringify(dirs)}})
    await until("document.querySelector('.el-table__row')?.offsetWidth")
    await wait(480)
    await trigger(button,0,"mouseenter")
    await wait(630)
    await shot(flag+"-hint")
    assert.match(await js("document.querySelector('.el-popover').innerText"),/bin&sbin/)
    await trigger(button,0,"mouseleave")
    await wait(450)
    await open()
    assert.equal(await js("document.querySelector('.custom-path .el-dialog__title').innerText"),service?"Custom Version Folder Path":"自定义版本路径")
    assert.deepEqual(await paths(),dirs || [])
    await shot(flag+(service?"-empty":"-existing"))
    await choose(add,0,{canceled:true,filePaths:[c]})
    await choose(add,0,{canceled:false,filePaths:[]})
    if (!service) await choose(edit,0,{canceled:false,filePaths:[a]})
    await trigger(add)
    await until("record.errors.includes('Error: fixture picker rejected')")
    assert.deepEqual(await paths(),dirs || [])
    await close(true)
    assert.deepEqual(await js("[record.saves,record.scans,proof.status()]"),[[],[],[true,false,false]])
    await open()
    const saves = []
    let values = dirs || []
    const check = async expected => {
      values = expected
      saves.push(values)
      assert.deepEqual(await paths(),values)
      assert.deepEqual(await js("[record.saves,record.scans,proof.status()]"),[saves,[],[false,false,false]])
    }
    if (service) {
      await choose(add,0,{canceled:false,filePaths:[a,b]})
      await check([a])
      await choose(add,0,{canceled:false,filePaths:[b]})
      await check([a,b])
    }
    await choose(add,0,{canceled:false,filePaths:[a]})
    await check([a,b,a])
    await shot(flag+"-added")
    await choose(edit,2,{canceled:false,filePaths:[c]})
    await check([a,c,a])
    await shot(flag+"-replaced")
    await trigger(edit,1)
    await wait(70)
    await check([c,a])
    await shot(flag+"-deleted")
    await close(!service)
    await until("record.scans.length===1")
    assert.deepEqual(await js("[record.scans,proof.status()]"),[[[flag,values]],[false,true,!service]])
    await shot(flag+"-rescan")
    await js("proof.finish(true)")
    await until("document.querySelectorAll('.el-table__row').length===2")
    assert.deepEqual(await js("proof.status()"),[true,false,false])
    await shot(flag+"-rescanned")
    await open()
    assert.deepEqual(await paths(),values)
    if (service) await shot(flag+"-existing")
    await js("record.failSave=true")
    await trigger(edit,3)
    await until("record.errors.includes('Error: fixture save rejected')")
    assert.deepEqual(await paths(),[c])
    assert.deepEqual(await js("proof.status()"),[false,false,false])
    await shot(flag+"-save-rejected")
    await close()
    await until("record.scans.length===2")
    await js("proof.finish(false)")
    await wait(300)
    assert.deepEqual(await js("proof.status()"),[false,false,false])
    assert.equal(await js("document.querySelectorAll('.el-table__row').length"),2)
    await shot(flag+"-scan-failed")
    await open()
    await js("record.failSave=false;window.Server.DataDirectoryReady=false")
    await trigger(edit,1)
    await until("record.saves.at(-1).length===0")
    await shot(flag+"-cleared")
    await close()
    assert.deepEqual(await js("[record.retries,record.scans.length,proof.status()]"),[service?1:0,2,[false,false,false]])
    // The original tracks any change, even when edits restore the initial list.
    await js("window.Server.DataDirectoryReady=true")
    await open()
    const longPath = "/Volumes/Build Tools/开发环境/" + "SDK and Packages/".repeat(6) + flag
    await choose(add,0,{canceled:false,filePaths:[longPath]})
    assert.deepEqual(await paths(),[longPath])
    await shot(flag+"-long")
    await trigger(edit,1)
    await until("record.saves.at(-1).length===0")
    for (const event of ["mousedown","mouseup","click"])
      await trigger(".el-overlay-dialog",0,event)
    await until("record.scans.length===3")
    assert.deepEqual(await js("record.scans.at(-1)"),[flag,[]])
    await js("proof.finish(true)")
    await until("document.querySelectorAll('.el-table__row').length===1")
    assert.deepEqual(await js("record.errors"),["Error: fixture picker rejected","Error: fixture save rejected"])
    console.log(flag+"-events",JSON.stringify(await js("record")))
  }
  console.log("PASS original macOS custom path dialogs")
}
