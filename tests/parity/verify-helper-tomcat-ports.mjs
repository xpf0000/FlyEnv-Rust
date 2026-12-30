// node tests/parity/verify-helper-tomcat-ports.mjs ../FlyEnv
// Exercise the pure #700 predicate at the pinned revision, without starting
// Electron, reading the user's registry or invoking any certificate code.
import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { readFileSync } from "node:fs"
import { stripTypeScriptTypes } from "node:module"
import { Script } from "node:vm"

const baseline = "c39c72dfa6bbfcd61c65fae29231b99460e8bc7c"
const original = execFileSync("git",["-C",process.argv[2] ?? "../FlyEnv","show",
  baseline+":src/fork/module/Host/index.ts"],{encoding:"utf8"})
const start=original.indexOf("const samePort = (a: AppHost, b: AppHost)")
const end=original.indexOf("if (conflict) {",start)
assert(start>0 && end>start)
const compare=new Script(stripTypeScriptTypes("(()=>{"+original.slice(start,end)+"return !!conflict})()"))
const table = JSON.parse(readFileSync(new URL("../../crates/modules/hosts/src/store/tomcat/ports.json",import.meta.url)))
for (const [label,port,web,useSSL,otherSSL,expected] of table) {
  const host = {id:2,type:"tomcat",name:"same.test",port,useSSL}
  const other = {id:1,type:"php",name:"same.test",port:web,useSSL:otherSSL}
  for (const [row,result] of [[other,expected],[{...other,type:undefined},expected],
    [{...other,id:2},false],[{...other,name:"different.test"},false],[{...other,type:"tomcat"},false]]) {
    assert.equal(compare.runInNewContext({host,hostList:[row]},{timeout:500}),result,label)
  }
}
console.log("PASS original Host.handleHost #700 predicate",table.length*5,"comparisons")
