const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")

module.exports = async ({root,w,js,until,wait}) => {
  const {rows} = JSON.parse(fs.readFileSync(path.join(root,"etcd-profiles.json"),"utf8"))
  const selected = rows.findIndex(row => row.run)
  assert.equal(rows.length,2)
  assert.ok(selected >= 0)
  w.setContentSize(1200,800)
  await w.loadFile(path.join(root,"capture-build","index.html"),{query:{selected:String(selected),running:String(selected)}})
  await until("document.querySelectorAll('.el-table__row').length === 2")
  assert.equal(await js("document.querySelectorAll('.el-radio-button').length"),5)
  assert.ok((await js("document.querySelector('.el-table__row .status.running').closest('tr').innerText")).includes(rows[selected].version))
  assert.equal(await js("document.querySelector('.el-table__row .truncate.current').innerText.trim()"),rows[selected].version)
  const capture = async name => {
    await wait(250)
    fs.writeFileSync(path.join(root,"original-etcd-"+name+".png"),(await w.webContents.capturePage()).toPNG())
  }
  await capture("service")
  const release = rows[selected].version
  for (const [index, view, name] of [[2,"config","etcd.yaml"],[3,"stdout",`etcd-${release}-start-out.log`],[4,"stderr",`etcd-${release}-start-error.log`]]) {
    const content=fs.readFileSync(path.join(root,name),"utf8")
    await js("document.querySelectorAll('.el-radio-button')["+index+"].click()")
    await until("window.visibleEditorValues().length === 1 && window.visibleEditorValues()[0] === "+JSON.stringify(content))
    await capture(view)
  }
  console.log("Pinned etcd: two installed rows, actual selected running version, shared YAML and both exact journal models.")
}
