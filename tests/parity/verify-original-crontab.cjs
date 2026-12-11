// Pinned Unix scheduler with its system command replaced by an in-memory user table.
const assert = require("node:assert/strict")
const fs = require("node:fs")
const path = require("node:path")
const os = require("node:os")
const crypto = require("node:crypto")
const { execFileSync, spawnSync } = require("node:child_process")
const { createRequire } = require("node:module")
const vm = require("node:vm")
const original = path.resolve(process.argv[2] || path.join(__dirname, "../../../FlyEnv"))
const ts = createRequire(path.join(original, "package.json"))("typescript")
const pin = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const root = fs.mkdtempSync(path.join(os.tmpdir(), "flyenv-original-unix-cron-"))
let table = "# outside\n\n@daily echo external\n@daily echo external\n"
const load = (source, imports) => {
  const text = execFileSync("git", ["-C", original, "show", pin + ":" + source], {encoding:"utf8"})
  const js = ts.transpileModule(text, {compilerOptions:{ module:ts.ModuleKind.CommonJS, target:ts.ScriptTarget.ES2022, esModuleInterop:true }}).outputText
  const module = {exports:{}}
  vm.runInNewContext(js, {module,exports:module.exports,process:{env:{HOME:root,SHELL:"/bin/sh",PATH:"/usr/bin:/bin"}},
    require(key) { assert.ok(Object.hasOwn(imports,key),key); return imports[key] }}, {filename:source})
  return module.exports
}
const utils = load("src/fork/module/Cron/utils.ts",{
  "@shared/CronExpression":{computeNextCronRun:()=>0}, os:{homedir:()=>root}, path, "./types":{GLOBAL_HOST_ID:0},
})
const {UnixSystemScheduler} = load("src/fork/module/Cron/UnixSystemScheduler.ts",{
  "@shared/EnvSync":{sync:async()=>({PATH:"/usr/bin:/bin"})},"@shared/utils":{isMacOS:()=>true},crypto,fs,path,os:{tmpdir:()=>root},
  "../../Fn":{
    chmod:fs.promises.chmod, mkdirp:dir=>fs.promises.mkdir(dir,{recursive:true}), remove:file=>fs.promises.rm(file,{force:true}),
    uuid:crypto.randomUUID,writeFile:fs.promises.writeFile,
    execPromise:async cmd=>{
      if (cmd==="crontab -l") return {stdout:table}
      const match=cmd.match(/^crontab '([^']+)'$/)
      assert.ok(match);assert.equal(path.dirname(match[1]),root)
      table=await fs.promises.readFile(match[1],"utf8");return {stdout:""}
    },
  },"./utils":utils,
})
async function run() {
  const cron=new UnixSystemScheduler(root)
  const job={id:"test-1",name:"private",command:"printf out; printf err >&2; exit 7",workDir:root,schedule:"*/5 * * * *",hostId:12,scope:"host"}
  await cron.install(job)
  const rows=await cron.listSystemTasks()
  assert.equal(rows.length,3)
  assert.equal(rows[0].id.split(":")[1],rows[1].id.split(":")[1]);assert.equal(rows[1].id.split(":")[2],"1")
  assert.equal(rows[2].id,"flyenv:test-1")
  const file=path.join(root,"tasks","test-1.sh")
  const result=spawnSync(file,[],{env:{HOME:root,PATH:"/usr/bin:/bin"}})
  assert.equal(result.status,7)
  const row=JSON.parse(fs.readFileSync(path.join(root,"runs","test-1.jsonl"),"utf8"))
  assert.equal(row.jobId,job.id);assert.equal(row.hostId,12);assert.equal(Buffer.from(row.outputBase64,"base64").toString(),"out")
  assert.equal(Buffer.from(row.errorBase64,"base64").toString(),"err")
  await cron.remove(job.id);assert.equal(fs.existsSync(file),false)
  assert.equal(table,"# outside\n@daily echo external\n@daily echo external\n")
  console.log("Pinned UnixSystemScheduler installed and removed one private wrapper. Duplicate external rows, real stdout/stderr/exit 7 and host ID verified.")
}
run().finally(()=>fs.rmSync(root,{recursive:true,force:true})).catch(error=>{console.error(error);process.exitCode=1})
