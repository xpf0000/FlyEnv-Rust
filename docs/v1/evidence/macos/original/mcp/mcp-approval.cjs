/** Exercise the pinned main process method with an in-memory native-dialog boundary. */
const fs = require("node:fs")
const vm = require("node:vm")
const path = require("node:path")
const assert = require("node:assert/strict")
const {execFileSync} = require("node:child_process")
const checkout = path.resolve(process.argv[2] || "../FlyEnv")
const pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const read = file => execFileSync("/usr/bin/git",["-C",checkout,"show",pin+":"+file],{encoding:"utf8"})
const ts = require(path.join(checkout,"node_modules/typescript"))
const original = read("src/main/core/MCPServer.ts")
const buttons = original.match(/^const APPROVAL_BUTTON = .*$/m)[0]
const method = original.match(/^  private async confirmTool\([\s\S]*?^  }$/m)[0]
const body = ts.transpileModule(buttons+"\n(class Probe {\n"+method+"\n})", {
  compilerOptions:{target:ts.ScriptTarget.ES2022}
}).outputText
const result = []
async function probe(lang) {
  const dict = JSON.parse(read("src/lang/"+lang+"/mcp.json"))
  const I18nT = (key,p={}) => dict[key.split(".")[1]].replace(/\{(\w+)\}/g,(_,k)=>p[k])
  for (const answer of [0,1,2,"closed","write-error","dialog-error"]) {
    const actions = []
    const dialog = { async showMessageBox(options) {
      actions.push(JSON.parse(JSON.stringify(options)))
      if (answer === "dialog-error") throw Error("Dialog unavailable")
      return { response: answer === "write-error" ? 2 : answer === "closed" ? options.cancelId : answer }
    }}
    const Probe = vm.runInNewContext(body,{dialog,I18nT})
    const instance = new Probe()
    instance.mcpConfig = {setConfig(value) {
      actions.push(JSON.parse(JSON.stringify(value)))
      if (answer==="write-error") throw Error("Disk unavailable")
    }}
    instance.onApprovalChanged = n => actions.push(n)
    const allowed = await instance.confirmTool("start_service",{flag:"php", version:"8.3"})
    assert.equal(allowed, [1,2,"write-error"].includes(answer))
    const [options,patch,notify] = actions
    assert.deepEqual(options.buttons,[dict.approvalCancel,dict.approvalAllowOnce,dict.approvalAlways])
    assert.equal(options.defaultId,0)
    assert.equal(options.cancelId,0)
    assert.equal(options.type,"warning")
    assert(options.detail.includes("flag: php\nversion: 8.3"))
    assert.equal(notify,answer===2?"start_service":undefined)
    assert.deepEqual(patch, [2,"write-error"].includes(answer) ? {approval:{start_service:"auto"}} : undefined)
    result.push({lang,answer,allowed,actions})
  }
}
;(async () => {
  await probe("en")
  await probe("zh")
  fs.writeFileSync(path.join(__dirname,"shots/approval.json"),JSON.stringify(result,null,2)+"\n")
  console.log("MCP confirmTool: 12 isolated cases passed")
})().catch(e=>{console.error(e);process.exitCode=1})
