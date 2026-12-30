import assert from "node:assert/strict"

// Loaded by scheduling.mjs with the normal installation table, an ordered
// preference store and a bridge that survives a change of table owner.
export async function runtimePreferences(installationTable, fixture, settle) {
  const a = {bin:"/opt/a/bin/node", installDir:"/opt/a", version:"24.0.0"}
  const b = {bin:"/opt/b/bin/node", installDir:"/opt/b", version:"22.0.0"}
  const upgraded = {...a, version:"24.1.0"}
  const broken = {bin:a.bin, installDir:a.installDir, error:{code:"version"}}
  const key = row => JSON.stringify(["node",row.version || "",row.bin,row.installDir])
  const data = {[a.bin]:"old", [b.bin]:"keep", junk:"unknown"}
  let disk = {selected:"", dirs:[], notes:{...data}}
  fixture.errors = []
  let writes = 0
  fixture.request = async (route, args) => {
    if (route === "nodePreferences.saveChecked") {
      assert.deepEqual(args.expected, disk)
      disk = structuredClone(args.value)
      writes++
    } else assert.equal(route,"nodePreferences.get")
    return structuredClone(disk)
  }
  let report = {items:[a,b], issues:[], error:null}
  let resume
  const client = {scanReport:async () => report}
  const open = () => installationTable("node","Node",client,() => true,{versioned:true})
  const first = open()
  const {list,provider,forgetRemoved} = first
  assert(await list.scan(false))
  assert.equal(disk.selected,a.bin)
  assert.equal(provider.notes.get(a.bin,a),"old")
  assert.equal(provider.notes.get(a.bin,broken),"")
  await provider.notes.save(a.bin,"  per release ",a)
  assert.deepEqual(disk.notes,{[key(a)]:"per release", [b.bin]:"keep", junk:"unknown"})
  report = {items:[upgraded,b], issues:[], error:null}
  await list.scan()
  assert.equal(provider.notes.get(a.bin,upgraded),"")
  assert.equal(disk.notes[key(a)],"per release")
  await provider.notes.save(a.bin,"new",upgraded)
  assert.equal(disk.notes[key(upgraded)],"new")
  const before = writes
  report = {items:[b], issues:[broken], error:null}
  let scans = 0
  client.scanReport = async () => {
    if (++scans === 1) await new Promise(resolve => { resume = resolve })
    return report
  }
  const earlier = list.scan()
  await settle()
  const normal = list.refreshAfterChange()
  const brew = first.refreshPreservingPreferences()
  resume()
  assert.deepEqual(await Promise.all([earlier, normal, brew]),[true,true,true])
  assert.equal(scans,2)
  assert.equal(writes,before)
  assert.equal(disk.selected,a.bin)
  await provider.notes.save(a.bin,"diagnostic",broken)
  assert.equal(disk.notes[key(broken)],"diagnostic")
  assert.equal(disk.notes[key(upgraded)],"new")
  await list.scan()
  assert.equal(list.selected(),b.bin)
  assert.equal(disk.selected,a.bin)
  await forgetRemoved(a.bin,upgraded)
  await list.refreshAfterChange()
  assert.equal(disk.notes[key(upgraded)],undefined)
  assert.equal(disk.notes[key(broken)],"diagnostic")
  assert.equal(disk.notes[key(a)],"per release")
  assert.equal(disk.notes[b.bin],"keep")
  assert.equal(disk.selected,b.bin)
  const reopened = open()
  assert(await reopened.list.scan(false))
  assert.equal(reopened.provider.notes.get(a.bin,broken),"diagnostic")
  await reopened.provider.notes.save(a.bin,"",broken)
  assert.equal(disk.notes[key(broken)],undefined)
  assert.deepEqual(fixture.errors,[])
  const other = installationTable("node","Node",client,() => true)
  await other.list.scan()
  await other.provider.notes.save(b.bin,"plain",b)
  assert.equal(disk.notes[b.bin],"plain")
  assert.equal(disk.notes[key(b)],undefined)
  disk.notes[a.bin]="unassigned"
  const invalid = {...broken, version:"99.1", unverified:true}
  assert.equal(reopened.provider.notes.get(a.bin,invalid),"")
  await reopened.provider.notes.save(a.bin,"folder version",invalid)
  assert.equal(disk.notes[a.bin],"unassigned")
  await reopened.forgetRemoved(a.bin,invalid)
  assert.equal(disk.notes[a.bin],"unassigned")
  assert.equal(disk.notes[key(invalid)],undefined)
  console.log("PASS installed version notes, stale binaries, invalid rows, removal, merged Homebrew refresh and unchanged opt-out")
}
