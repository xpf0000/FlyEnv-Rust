const fs = require("node:fs")
const path = require("node:path")
module.exports = async ({root,w,js,until,wait}) => {
  for (const [width,height,theme,lang] of [[1200,800,"light","en"],[800,640,"dark","zh"],[1519,934,"light","en"]]) {
    w.setContentSize(width,height)
    await w.loadFile(path.join(root,"capture-build/index.html"),{query:{tool:"SystemEnv",width:String(width),theme,lang,os:"windows"}})
    const rows=".tools-system-env tr.el-table__row"
    const label=".system-env-form-item .el-form-item__label"
    const action=rows+":nth-child(2) td:nth-child(3) button"
    await until(`document.querySelectorAll("${rows}").length===3`)
    const click=(selector,index=0)=>js("document.querySelectorAll("+JSON.stringify(selector)+")["+index+"].click()")
    async function capture(state) {
      await wait(500)
      const metrics=await js(`JSON.stringify(Object.fromEntries([".tools-system-env .nav",
        ".system-env-form-item .el-form-item__label",".el-form-item__label .el-button",".el-form-item__label .el-button-group",
        ".tools-system-env .el-table",".tools-system-env .el-table th",".tools-system-env tr.el-table__row",
        ".tools-system-env tr.el-table__row td:nth-child(3) button",".el-dialog",".el-dialog .el-input",
        ".el-dialog .el-dialog__footer button",".el-popconfirm",".el-badge__content.is-dot"].map(key=>{
          const element=document.querySelector(key)
          if(!element) return [key,null]
          const {x,y,width,height}=element.getBoundingClientRect()
          return [key,[x,y,width,height,getComputedStyle(element).backgroundColor]]
        })))`)
      console.log("windows",width,state,metrics)
      fs.writeFileSync(path.join(root,`original-windows-env-${width}-${state}.png`),(await w.webContents.capturePage()).toPNG())
    }
    await capture("ready")
    await click(label+" button")
    await until("!!document.querySelector('.el-dialog input')")
    await capture("add")
    await click(".el-dialog__footer button")
    await until("!document.querySelector('.el-dialog')")
    await click(action,2)
    await until("!!document.querySelector('.el-dialog input')")
    await capture("edit")
    await click(".el-dialog__footer button")
    await until("!document.querySelector('.el-dialog')")
    await click(action,1)
    await capture("dirty")
    await click(label+" .el-button-group button")
    await click(action,3)
    await until("!!document.querySelector('.el-popconfirm')")
    await capture("remove")
  }
}
