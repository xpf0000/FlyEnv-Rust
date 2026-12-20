const fs = require('node:fs')
const path = require('node:path')
module.exports = async ({ root,w,js,until,wait }) => {
  for (const state of ['list','edit','readonly']) {
    for (const [width,theme,lang] of [[800,'dark','zh'],[1200,'light','en']]) {
      w.setContentSize(width,800)
      await w.loadFile(path.join(root,'capture-build/index.html'),{query:{tool:'SystemEnv',width:String(width),theme,lang}})
      await until('document.querySelectorAll(".tools-system-env .file").length === 3')
      async function save(name) {
        await wait(550)
        const shot = 'system-env-'+width+'-'+lang+'-'+theme+'-'+name
        const boxes = await js(`[...document.querySelectorAll('.tools-system-env,.tools-system-env .nav,.file,.file button,.el-drawer,.el-drawer .nav,.el-drawer button,.monaco-editor,.el-message-box')].map(node=>{
          const {x,y,width,height}=node.getBoundingClientRect()
          return [node.classList[0],x,y,width,height,getComputedStyle(node).backgroundColor]
        })`)
        fs.writeFileSync(path.join(root, 'original-tools-'+shot+'.png'), (await w.webContents.capturePage()).toPNG())
        console.log(shot, JSON.stringify(boxes))
      }
      if (state !== 'list') {
        await wait(900)
        await js(`document.querySelectorAll('.file button')[${state==='edit'?0:1}].click()`)
        await until('document.querySelector(".monaco-editor")')
      }
      await save(state)
      if (state === 'edit') {
        await js('document.querySelector(".el-drawer button").click()')
        await until('document.querySelector(".el-message-box")')
        await save('confirm')
      }
    }
  }
}
