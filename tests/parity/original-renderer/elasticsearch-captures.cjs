const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
module.exports = async ({root,w,js,until,wait}) => {
  const rows = JSON.parse(fs.readFileSync(path.join(root,"elasticsearch-rows.json"),"utf8"))
  w.setContentSize(1200,800)
  async function shot(name) {
    await wait(230)
    fs.writeFileSync(path.join(root, "original-elasticsearch-"+name+".png"),(await w.webContents.capturePage()).toPNG())
  }
  for (const [i,row] of rows.entries()) {
    await w.loadFile(path.join(root,"capture-build","index.html"),{query:{selected:String(i)}})
    await until("document.querySelectorAll('.service-table .el-table__row').length === 2")
    const tabs=await js("Array.from(document.querySelectorAll('.el-radio-button__inner'),e=>e.innerText)")
    assert.deepEqual(tabs.slice(-4),["elasticsearch.yml","jvm.options","log4j2.properties","Log"])
    assert.equal(tabs.length,6)
    assert.equal((await js("document.querySelector('.service-table .current').innerText")).trim(),row.version)
    await shot("running-"+(i+1))
    for(const [j,file] of ["elasticsearch.yml","jvm.options","log4j2.properties","elasticsearch.log"].entries()) {
      await js("document.querySelectorAll('.el-radio-button')["+(j+2)+"].click()")
      const bytes=fs.readFileSync(path.join(root,i+"-"+file),"utf8")
      await until("window.readModel().some(t=>t==="+JSON.stringify(bytes)+")")
      if(i===0 && j===0) await shot("config")
      if(i===1 && j===3) await shot("log")
    }
    console.log("Pinned Elasticsearch",row.version,"six tabs, selected row and four exact private documents")
  }
}
