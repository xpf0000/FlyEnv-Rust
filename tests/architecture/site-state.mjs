// From FlyEnv-Rust: node --experimental-transform-types tests/architecture/site-state.mjs
// Uses Node 24 and the reference FlyEnv checkout's existing TypeScript compiler.
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { createRequire, registerHooks } from "node:module"
import { resolve } from "node:path"
import { setImmediate as flush } from "node:timers/promises"
import { pathToFileURL } from "node:url"

const ts = createRequire(resolve("../FlyEnv/package.json"))("typescript")
const moduleUrl = pathToFileURL(resolve("src/modules/Hosts/Module.tsx"))
const stubs = {
  nsh: 'export const Clipboard={}, platform={os:"macos"}; export function signal(v) { const read=()=>v; read.set=x=>{v=x}; return read }',
  "flyenv-native": "export const FlyEnv={request:(...args)=>globalThis.siteTest.request(...args)}",
  "../../core/Notification": "export const fail=e=>globalThis.siteTest.errors.push(String(e)), notify=k=>globalThis.siteTest.notices.push(k)",
  "../../components/UI": "export const confirm=(...args)=>globalThis.siteTest.confirm(...args)",
  "./Page": 'export const Editor="editor", Page="page"',
}
const hooks = registerHooks({
  resolve(name, context, next) {
    if (Object.hasOwn(stubs, name)) return { shortCircuit:true, url:"data:text/javascript," + encodeURIComponent(stubs[name]) }
    if (name.startsWith(".") && !name.endsWith(".ts"))
      return next(name + (/^\.\.\/(\.\.\/)?lang$/.test(name) ? "/index.ts" : ".ts"), context)
    return next(name, context)
  },
  load(id, context, next) {
    if (id !== moduleUrl.href) return next(id, context)
    const {outputText} = ts.transpileModule(readFileSync(moduleUrl, "utf8"), {
      fileName: "Module.tsx",
      compilerOptions: {target:ts.ScriptTarget.ESNext, module:ts.ModuleKind.ESNext,
        jsx:ts.JsxEmit.React, jsxFactory:"jsx", jsxFragmentFactory:"fragment"},
    })
    // Evaluate a snapshot of the actual Page / external Editor props only.
    const view = 'const If="if", fragment="fragment", jsx=(kind,props,...children)=>({kind,props,children});\n'
    return {shortCircuit:true, format:"module", source:view + outputText}
  },
})
function props(node, target) {
  if (!node || (node.kind === "if" && !node.props.when)) return
  if (node.kind === target) return node.props
  if (typeof node.kind === "function") return props(node.kind(node.props), target)
  for (const child of node.children) {
    const result = props(child, target)
    if (result) return result
  }
}

const seed = {root:"/private/tmp/Example Site/public", nginxRewrite:JSON.parse(readFileSync("contracts/php-templates.json")).Laravel.rewrite}
const first = {bin:"/php84/sbin/php-fpm", phpBin:"/php84/bin/php", version:"8.4.23"}
const second = {bin:"/php83/sbin/php-fpm", version:"8.3.32"}
const snapshot = {items:[], revision:"v1", staged:false, applyError:null}
const saved = {...snapshot, revision:"v2", applyError:"Site port already in use"}
const deferred = () => Promise.withResolvers()

try {
  const {createHostsModule} = await import(moduleUrl)
  const fixture = () => {
    const calls = [], scans = [], confirmations = [], answers = []
    const backend = {sites:()=>snapshot, saveSite:()=>saved, applySites:()=>({...saved,applyError:null,staged:true})}
    const bridge = globalThis.siteTest = {
      notices:[], errors:[],
      async request(route, body) {
        calls.push([route,JSON.parse(body)])
        return JSON.stringify(await backend[route.slice("hosts.ext.".length)]())
      },
      async confirm(title, body) {
        confirmations.push([title,body])
        assert.ok(answers.length, "Unexpected confirmation: " + body)
        return answers.shift()
      },
    }
    const host = createHostsModule(() => {
      const scan = deferred()
      scans.push(scan)
      return scan.promise
    }, {running:()=>false, refresh() {}})
    const editor = () => props(host.projectEditor(),"editor")
    const page = () => props(host.page(),"page")
    return {host, editor, page, backend, calls, scans, confirmations, answers, ...bridge}
  }
  {
    const {host, editor, page, backend, calls, errors, notices, scans} = fixture()
    assert.equal(editor(),undefined)
    backend.sites = () => {throw Error(JSON.stringify({code:"read",message:"Cannot read host.json"}))}
    assert.equal(await host.fromProject(seed),false)
    assert.deepEqual(errors,["Cannot read host.json"])
    assert.deepEqual(notices,[])
    backend.sites = () => snapshot
    assert(await host.fromProject(seed))
    assert.equal(editor().state.site.root,seed.root)
    assert.equal(editor().state.site.nginxRewrite,seed.nginxRewrite)
    editor().change({site:{...editor().state.site,name:"private.test"}})
    assert.equal(await host.fromProject({...seed,root:"/other"}),false)
    assert.deepEqual(notices,["busy"])
    scans[0].resolve([{bin:"/invalid",version:""},first,second])
    await flush()
    assert.equal(editor().state.site.phpBin,first.bin)
    assert.equal(editor().state.site.name,"private.test")
    assert.equal(page().draft.site.root,seed.root)
    assert.deepEqual(calls.map(([key])=>key),["hosts.ext.sites","hosts.ext.sites"])
    host.dispose()
  }
  {
    const {host, page, editor, scans, calls, answers, confirmations} = fixture()
    assert(await host.fromProject(seed))
    await editor().close()
    assert.equal(editor(),undefined)
    const existing = {id:"existing",...seed,name:"old.test",phpBin:null,httpPort:80,httpsPort:443}
    page().edit(existing)
    assert.equal(await host.fromProject(seed),false)
    assert.equal(editor(),undefined)
    scans[1].resolve([second])
    scans[0].resolve([first])
    await flush()
    assert.equal(page().draft.site.phpBin,null)
    assert.deepEqual(page().versions,[second])
    await page().close()
    assert(await host.fromProject(seed))
    editor().change({runtimeTouched:true,site:{...editor().state.site,phpBin:null}})
    scans[2].resolve([first])
    await flush()
    assert.equal(editor().state.site.phpBin,null)
    answers.push(false)
    await editor().save(editor().state.site)
    assert.match(confirmations[0][1],/static site/i)
    assert.equal(calls.length,1)
    assert(host.dirty())
    assert(editor())
    host.dispose()
  }
  {
    // Late discovery changes the draft while a native warning awaits a reply.
    const {host, editor, answers, confirmations, calls, scans, notices} = fixture()
    assert(await host.fromProject(seed))
    const warning = deferred()
    answers.push(warning.promise)
    const pending = editor().save(editor().state.site)
    scans[0].resolve([first])
    await flush()
    warning.resolve(true)
    await pending
    assert.equal(calls.length,1)
    assert.equal(editor().state.site.phpBin,first.bin)
    answers.push(true)
    await editor().save(editor().state.site)
    assert.equal(editor(),undefined)
    assert.equal(confirmations[1][1],saved.applyError)
    assert.deepEqual(calls.map(([key])=>key),["hosts.ext.sites","hosts.ext.saveSite","hosts.ext.applySites"])
    assert.equal(calls[1][1].revision,"v1")
    assert.equal(calls[1][1].site.phpBin,first.bin)
    assert.equal(calls[1][1].site.nginxRewrite,seed.nginxRewrite)
    assert.deepEqual(notices,["sites.stagedServers"])
    host.dispose()
  }
  {
    const {host, editor, page, scans, answers, calls, confirmations} = fixture()
    assert(await host.fromProject(seed))
    scans[0].resolve([])
    await flush()
    answers.push(true,false)
    await editor().save(editor().state.site)
    assert.match(confirmations[0][1],/static site/i)
    assert.equal(confirmations[1][1],saved.applyError)
    assert.equal(editor(),undefined)
    assert.equal(page().snapshot.revision,"v2")
    assert.equal(page().snapshot.applyError,saved.applyError)
    assert.deepEqual(calls.map(([key])=>key),["hosts.ext.sites","hosts.ext.saveSite"])
    host.dispose()
  }
  console.log("PASS PHP site handoff, late discovery, static warning, retry and staged status")
} finally {
  hooks.deregister()
  delete globalThis.siteTest
}
