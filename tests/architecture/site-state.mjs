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
  nsh: 'export const Clipboard={writeText:value=>globalThis.siteTest.clipboard.push(value)}, platform={os:"macos"}, cleanup=f=>globalThis.siteTest.onCleanup?.(f), effect=f=>f(); export function signal(v) { const read=()=>v; read.set=x=>{v=x}; return read }',
  "flyenv-native": "export const TomcatPanel={}, FlyEnv={request:(...args)=>globalThis.siteTest.request(...args)}",
  "../../core/Notification": "export const fail=e=>globalThis.siteTest.errors.push(String(e)), messageError=fail, notify=(k,m)=>globalThis.siteTest.notices.push(k ?? m)",
  "../../components/UI": "export const confirm=(...args)=>globalThis.siteTest.confirm(...args)",
  "./Page": 'export const Editor="editor", Page="page"',
  "./SiteRows": 'export const siteActions=actions=>actions',
  "./Toolbar": 'export const SiteToolbar="toolbar"',
  "./SiteLogs": 'export const SiteLogs="logs"',
  "./SiteVhost": 'export const SiteVhost="vhost", templateChoices=()=>[]',
  "./SiteDns": 'export const SiteDns="dns", dnsPending=state=>!!state.error',
  "./SystemHosts": 'export const SystemHosts="hosts"',
  "./LegacySiteImport": 'export const LegacySiteImport="import"',
}
const hooks = registerHooks({
  resolve(name, context, next) {
    if (Object.hasOwn(stubs, name)) return { shortCircuit:true, url:"data:text/javascript," + encodeURIComponent(stubs[name]) }
    if (name.startsWith(".") && !name.endsWith(".ts"))
      return next(name + (/^\.\.\/(\.\.\/)?(lang|bridge)$/.test(name) ? "/index.ts" : ".ts"), context)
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
  const fixture = (services = {}) => {
    const calls = [], scans = [], confirmations = [], answers = []
    const backend = {sites:()=>snapshot, saveSite:()=>saved, applySites:()=>({...saved,applyError:null,staged:true})}
    const bridge = globalThis.siteTest = {
      notices:[], errors:[], clipboard:[],
      async request(route, body) {
        if (route === "hosts.ext.siteDnsStatus") return JSON.stringify({enabled:false, error:null})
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
    }, {running:()=>false, installed:()=>false, refresh() {}, ...services})
    const editor = () => props(host.projectEditor(),"editor")
    const page = () => props(host.page(),"page")
    return {host, editor, page, backend, calls, scans, confirmations, answers, ...bridge}
  }
  {
    const {host, page, backend, calls, notices, clipboard} = fixture()
    assert(await host.fromProject(seed))
    const actions = page().certificates
    backend.siteCertificateAuthority = () => null
    backend.revealSiteAuthority = () => false
    await assert.rejects(actions.copy("command"), /Save a site with a generated certificate first/)
    await assert.rejects(actions.reveal(), /Save a site with a generated certificate first/)
    assert.deepEqual(clipboard, [])
    const certificate = "/path with spaces/O'Brien/$HOME/$(id)/FlyEnv-Root-CA.crt"
    backend.siteCertificateAuthority = () => ({certificate})
    backend.revealSiteAuthority = () => true
    await actions.copy("command")
    await actions.copy("path")
    await actions.reveal()
    assert.deepEqual(clipboard, [
      "/usr/bin/sudo /usr/bin/security add-trusted-cert -d -r trustRoot -k /Library/Keychains/System.keychain '/path with spaces/O'\\''Brien/$HOME/$(id)/FlyEnv-Root-CA.crt'",
      certificate,
    ])
    assert.deepEqual(notices, ["copied","copied"])
    assert.deepEqual(calls.slice(1), ["siteCertificateAuthority","revealSiteAuthority","siteCertificateAuthority",
      "siteCertificateAuthority","revealSiteAuthority"].map(name=>["hosts.ext."+name,{}]))
    host.dispose()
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
    let repairs=0
    const {host, page, editor, calls, backend, answers, confirmations, errors} = fixture({
      enableWriter: async () => { repairs++; return false },
    })
    assert(await host.fromProject(seed))
    const item = { ...editor().state.site, name:"auto.test", phpBin:first.bin, useSsl:true, autoSsl:true }
    backend.saveSite = () => ({...snapshot, revision:"v2", certificateError:"authorization declined"})
    await editor().save(item)
    assert.equal(editor(),undefined)
    assert.equal(page().snapshot.revision,"v2")
    assert.equal(page().snapshot.applyError,null)
    assert.match(errors[0],/Site saved.*SSL.*\nauthorization declined/s)
    assert.deepEqual(confirmations,[])
    assert.equal(repairs,0)
    backend.saveSite = () => ({...snapshot,revision:"v3",certificateNeedsHelper:true,
      certificateError:"The FlyEnv Helper is not installed"})
    assert(await page().quick("v2","101",item))
    assert.equal(repairs,1)
    assert.match(errors.pop(),/Site saved.*SSL.*\nFlyEnv needs to install a helper program$/s)
    backend.saveSite = () => ({...snapshot,revision:"v3"})
    answers.push(true)
    await page().park({...item,id:"101"})
    assert(await page().quick("v3","101",{...item,autoSsl:false}))
    assert(await page().quick("v3","101",{...item,useSsl:false}))
    assert.deepEqual(calls.filter(([route])=>route.endsWith(".saveSite")).map(([,body])=>body.trustCertificate),
      [true,true,true,undefined,undefined])
    assert.equal(confirmations.length,1) // only park
    assert(!calls.some(([route])=>route.endsWith(".applySites")))
    assert.equal(errors.length,1)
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
    assert.deepEqual(notices,[])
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
  {
    // A successful registration hands its committed revision to the running
    // Tomcat owner once. Sorting, retrying and cancelling are not registrations.
    const restarts = []
    const {host, page, backend, answers, calls, notices, errors} = fixture({
      reloadTomcat: async revision => restarts.push(revision),
    })
    const item = {id:"101", ...seed, name:"demo.test", phpBin:null, httpPort:18080, httpsPort:18443}
    const list = revision => ({...snapshot, items:[item], total:1, revision, staged:true})
    // A restart may repair files. The subsequent read must see the committed write.
    let disk = list("v1")
    backend.sites = () => disk
    backend.siteServices = () => ({tomcatRunning:true, firstSiteReady:false})
    const write = deferred()
    backend.saveSite = () => write.promise
    assert(await host.initialize())
    const change = page().quick("v1",item.id,item)
    assert(host.inUse())
    assert(!await page().quick("v1",item.id,item))
    disk = list("v2")
    write.resolve(disk)
    assert(await change)
    assert(!host.inUse())
    assert.deepEqual(restarts,["v2"])
    assert.equal(page().snapshot.revision,"v2")
    backend.saveSite = () => (disk = list("v3"))
    answers.push(true,false)
    await page().park(item)
    assert.equal(page().snapshot.revision,"v3")
    await page().remove(item)
    assert.deepEqual(calls.filter(([route])=>route.endsWith(".saveSite")).map(([,body])=>[body.revision,!!body.park]),[["v1",false],["v2",true]])
    assert(!calls.some(([route])=>route.endsWith(".removeSite")))
    backend.positionSite = () => list("v4")
    page().position("v3",item.id,true,0)
    await flush()
    backend.applySites = () => list("v4")
    page().apply()
    await flush()
    assert.equal(page().snapshot.revision,"v4")
    assert.deepEqual(restarts,["v2","v3"])
    backend.siteServices = () => ({tomcatRunning:false, firstSiteReady:true})
    backend.removeSite = () => ({...snapshot, revision:"v5", staged:true})
    answers.push(true)
    await page().remove(item)
    assert.deepEqual(calls.filter(([route])=>route.endsWith(".siteServices")).map(([,body])=>body.revision),["v2","v3","v5"])
    assert.deepEqual(restarts,["v2","v3"])
    assert.deepEqual(notices,[])
    assert.deepEqual(errors,[])
    host.dispose()
  }
  {
    // Even a failed JVM can have renewed a certificate before it exits.
    // Only refresh the committed snapshot. Do not replay the registration.
    const {host, page, backend, calls, errors} = fixture({
      reloadTomcat: async () => { throw Error("JVM exited after certificate renewal") },
    })
    const item = {...seed, id:"101", name:"demo.test"}
    const renewed = {...item, cert:"renewed.crt"}
    let disk = snapshot
    backend.sites = () => disk
    backend.siteServices = () => ({tomcatRunning:true, firstSiteReady:false})
    backend.saveSite = () => {
      disk = {...snapshot, items:[renewed], revision:"v3"}
      return {...snapshot, items:[item], revision:"v2"}
    }
    assert(await host.initialize())
    assert(await page().quick("v1", item.id, item))
    assert.equal(page().snapshot.revision,"v3")
    assert.equal(page().snapshot.items[0].cert,"renewed.crt")
    assert.deepEqual(calls.map(([key])=>key),["hosts.ext.sites","hosts.ext.saveSite","hosts.ext.siteServices","hosts.ext.sites"])
    assert.match(errors.join(" "),/JVM exited after certificate renewal/)
    host.dispose()
  }
  {
    // A service check returning after the page was disposed must not launch a restart.
    const restarts = []
    const {host, page, backend, calls} = fixture({reloadTomcat:async revision=>restarts.push(revision)})
    const state = deferred()
    backend.saveSite = () => ({...snapshot, revision:"v2", staged:true})
    backend.siteServices = () => state.promise
    assert(await host.initialize())
    const pending = page().quick("v1","101",seed)
    await flush()
    assert.equal(calls.at(-1)[0],"hosts.ext.siteServices")
    host.dispose()
    state.resolve({tomcatRunning:true, firstSiteReady:false})
    assert(!await pending)
    assert.deepEqual(restarts,[])
  }
  {
    const {platform} = await import("nsh")
    platform.os = "linux"
    let questions = 0
    const {host,page,backend,calls} = fixture({
      enableWriter: async () => { questions++; return false },
    })
    backend.systemHostsPreview = () => { throw Error("unavailable") }
    assert(await host.initialize())
    props(page().selector({}),"toolbar").openHosts()
    const drawer = props(host.page(),"hosts")
    assert.equal(drawer.writer.enable,undefined)
    await assert.rejects(drawer.read())
    assert.deepEqual(calls.at(-1),["hosts.ext.systemHostsPreview",{manual:true}])
    assert.equal(questions,0)
    host.dispose()
    platform.os = "macos"
  }
  {
    const {platform} = await import("nsh")
    const {TomcatPanel} = await import("flyenv-native")
    platform.os = "windows"
    const preview = {token:"preview-1", count:1, entries:[]}
    const commands = page => props(page().selector({}),"toolbar").commands
    {
      // Tomcat owns the most recent registry while it is selected. The Web
      // page can still have the pre-add or pre-delete snapshot.
      for (const total of [0, 1]) {
        const {host,page,backend,calls} = fixture()
        backend.sites = () => ({...snapshot,total})
        assert(await host.initialize())
        for (const hasSites of [true, false]) {
          const toolbar = props(page().selector({total:()=>0,hasSites:()=>hasSites}),"toolbar")
          assert.equal(toolbar.commands[0].disabled,!hasSites)
        }
        assert.equal(calls.length,1)
        host.dispose()
      }
    }
    for (const success of [true,false]) {
      let choices = 0
      const {host,page,calls,notices,errors,backend} = fixture({
        windowsHosts: async operation => { choices++; return operation() },
      })
      const completion = deferred()
      backend.applyLegacySites = () => ({...snapshot, total:1, revision:"registered"})
      backend.syncSiteHosts = async () => {
        await completion.promise
        if (!success) throw new Error("hosts sync refused")
        return false // Already up to date, not a failed registration.
      }
      assert(await host.initialize())
      const [save, load] = commands(page)
      assert.equal(save.id,"site-export")
      assert(save.disabled)
      assert.equal(load.id,"site-import-backup")
      TomcatPanel.previewWebSites = async () => null
      await load.run()
      await flush()
      assert.equal(props(host.page(),"import"),undefined)
      TomcatPanel.previewWebSites = async () => JSON.stringify(preview)
      await load.run()
      await flush()
      const dialog = props(host.page(),"import")
      assert.deepEqual(dialog.initial,preview)
      assert.equal(choices,0)
      const network = props(page().selector({}),"toolbar").network
      const done = dialog.actions.apply(preview.token)
      await flush()
      assert(network.busy())
      assert.equal(props(host.page(),"import"),undefined)
      assert.equal(page().snapshot.revision,"registered")
      await assert.rejects(network.configure({revision:"v1", enabled:false, writeHosts:false, ipv6:true}))
      await assert.rejects(dialog.actions.apply(preview.token), {code:"staleImport"})
      assert.deepEqual(notices,[])
      assert.deepEqual(errors,[])
      completion.resolve()
      await done
      assert(!network.busy())
      assert.equal(choices,1)
      assert.equal(page().snapshot.revision,"registered")
      assert.equal(props(host.page(),"import"),undefined)
      assert.deepEqual(calls.map(([name])=>name),["hosts.ext.sites","hosts.ext.applyLegacySites","hosts.ext.syncSiteHosts"])
      assert.deepEqual(calls[1][1],{token:preview.token})
      assert.deepEqual(notices,success ? ["success"] : [])
      assert.deepEqual(errors,success ? [] : ["hosts sync refused"])
      assert(!commands(page)[0].disabled)
      TomcatPanel.exportWebSites = async () => null
      await commands(page)[0].run()
      await flush()
      assert.equal(choices,1)
      assert.deepEqual(notices,success ? ["success"] : [])
      TomcatPanel.exportWebSites = async () => 0
      commands(page)[0].run()
      await flush()
      assert.equal(notices.at(-1),"success")
      assert.equal(notices.length,success ? 2 : 1)
      assert.equal(choices,1)
      host.dispose()
    }
    {
      const {host,page,calls,notices,backend} = fixture()
      backend.cancelLegacySites = () => true
      assert(await host.initialize())
      for (const code of ["legacySites","legacySitesLimit"]) {
        TomcatPanel.previewWebSites = async () => { throw Error(JSON.stringify({code,message:"not UI text"})) }
        commands(page)[1].run()
        await flush()
        assert.equal(props(host.page(),"import"),undefined)
      }
      assert.deepEqual(notices,["Fail","The file is too large, please select the correct configuration file"])
      TomcatPanel.previewWebSites = async () => JSON.stringify(preview)
      commands(page)[1].run()
      await flush()
      // Leave between the picker returning and the dialog mounting.
      host.dispose()
      await flush()
      assert.deepEqual(calls.at(-1),["hosts.ext.cancelLegacySites",{token:preview.token}])
      assert.equal(calls.length,2)
    }
    // Router's keyed page can unmount without disposing its lazy module.
    for (const mounted of [false,true]) {
      const {host,page,calls,backend} = fixture()
      backend.cancelLegacySites = () => true
      assert(await host.initialize())
      const cleanup = []
      globalThis.siteTest.onCleanup = fn => cleanup.push(fn)
      host.page()
      delete globalThis.siteTest.onCleanup
      const picker = deferred()
      TomcatPanel.previewWebSites = () => picker.promise
      commands(page)[1].run()
      if (mounted) {
        picker.resolve(JSON.stringify(preview))
        await flush()
        assert.deepEqual(props(host.page(),"import").initial,preview)
      }
      for (const leave of cleanup.reverse()) leave()
      if (!mounted) picker.resolve(JSON.stringify(preview))
      await flush()
      assert.equal(props(host.page(),"import"),undefined)
      assert.deepEqual(calls.at(-1),["hosts.ext.cancelLegacySites",{token:preview.token}])
      host.dispose()
      await flush()
      assert.equal(calls.length,2)
    }
    const slow = deferred()
    let picks = 0
    const {host,page,calls,backend} = fixture()
    backend.cancelLegacySites = () => true
    assert(await host.initialize())
    TomcatPanel.previewWebSites = async () => { picks++; return slow.promise }
    commands(page)[1].run()
    commands(page)[1].run()
    host.dispose()
    slow.resolve(JSON.stringify(preview))
    await flush()
    assert.equal(picks,1)
    assert.deepEqual(calls.at(-1),["hosts.ext.cancelLegacySites",{token:preview.token}])
    assert.equal(calls.length,2)
    platform.os = "macos"
    console.log("PASS Windows backup cancellation, late preview, registration and independent Hosts synchronization")
  }
  console.log("PASS PHP handoff, static warning, retry, quick edit, park, cancel, Tomcat state and late result without a stopped-server notice")
} finally {
  hooks.deregister()
  delete globalThis.siteTest
}
