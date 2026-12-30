const fs = require("node:fs"), path = require("node:path"), assert = require("node:assert/strict")
module.exports = async ({root,w,until,js,wait}) => {
  for (const [theme,width,height] of [["light",1200,800],["dark",800,640],["light",1519,934]]) {
    w.setContentSize(width,height)
    for (const state of ["ready","read","write","reload"]) {
      await w.loadFile(path.join(root,"capture-build","index.html"),{query:{theme,state}})
      await until('document.querySelector(".host-vhost .tool button:last-child")')
      if (state !== "read") await until('document.querySelector(".host-vhost .monaco-editor .view-lines")')
      await wait(510)
      const press = i => js('document.querySelectorAll(".host-vhost .tool button")['+i+'].click()')
      if (state === "ready") await press(0)
      else await press(1)
      if (state !== "ready") {
        await until('document.querySelector(".el-message--error")')
        await wait(410)
      }
      const record = await js(`(() => {
        const query = [".host-vhost .nav",".host-vhost .main-wapper",".host-vhost .tool",
          ".host-vhost .tool button:first-child",".host-vhost .tool button:last-child"]
        const token = document.querySelector(".host-vhost .monaco-editor .view-line span span")
        return {
          font: token ? getComputedStyle(token).fontFamily : null,
          frames: query.map(selector => {
            const r=document.querySelector(selector).getBoundingClientRect()
            return [r.x,r.y,r.width,r.height]
          }),
          messages: [...document.querySelectorAll(".el-message__content")].map(node => node.innerText.trim()),
          loaded: !!document.querySelector(".host-vhost .monaco-editor"),
          events: window.events.map(row => row[0]),
        }
      })()`)
      assert.deepEqual(record.events,{ready:["readHosts","reveal"],read:["readHosts"],
        write:["readHosts","replaceHosts"],reload:["readHosts","replaceHosts","readHosts"]}[state])
      assert.equal(record.loaded, ["ready","write"].includes(state))
      assert.equal(record.font, record.loaded ? "Menlo" : null)
      assert.equal(record.messages.length, {ready:0,read:1,write:1,reload:2}[state])
      console.log("manual",width,state,JSON.stringify(record))
      fs.writeFileSync(path.join(root,"original-manual-hosts-"+width+"-"+state+".png"),(await w.webContents.capturePage()).toPNG())
    }
  }
}
