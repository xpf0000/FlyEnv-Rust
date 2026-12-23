import assert from "node:assert/strict"
import { registerHooks } from "node:module"
const fake = "export const signal=v=>{const f=()=>v;f.set=x=>v=x;f.update=fn=>v=fn(v);return f}"
registerHooks({
  resolve(id, ctx, next) {
    if (id === "../../lang/index")
      return { url: "data:text/javascript,export const t=k=>k", shortCircuit: true }
    return id === "nsh"
      ? { url: "data:text/javascript," + encodeURIComponent(fake), shortCircuit: true }
      : next(id, ctx)
  },
})
const { GroupModel } = await import("../../src/modules/StartupGroup/Model.ts")
const { serviceTargets } = await import("../../src/core/Module/StartupTargets.ts")
const bin = "/fixture/sbin/nginx"
const calls = []
let service = { state: "stopped" }
const controller = {
  installations: () => [{ bin, installDir: "/fixture", version: "1.28.0" }],
  refreshStatus: async () => true,
  serviceBusy: () => false,
  service: () => service,
  async serviceAction(action, target) {
    calls.push([action, target])
    service = action === "start" ? { state: "running", bin, pid: 678 } : { state: "stopped" }
    return true
  },
}
const member = (module) => ({
  id: module, module, type: "service-version", versionBin: bin, versionPath: "/fixture",
})
const group = {
  id: "group", name: "Web", continueOnFailure: true,
  items: [member("failure"), member("nginx")],
}
const model = new GroupModel({ read: async () => ({ groups: [group], revision: "1" }) }, () => [
  { typeFlag: "nginx", startupTargets: serviceTargets(controller, async () => true, { switchVersion: true }) },
  { typeFlag: "failure", startupTargets: async () => [{
    kind: "service-version", identity: "/fixture", path: "/fixture", bin,
    state: () => "stopped", run: async () => { throw new Error("isolated failure") },
  }] },
])
assert.equal(await model.load(), true)
for (const outcome of ["started", "skipped"]) {
  assert.equal(await model.run("group", "start", undefined, false), false)
  assert.deepEqual(model.results().map((row) => row.outcome), ["failed", outcome])
  assert.deepEqual(calls, [["start", bin]])
  assert.equal(service.pid, 678)
}
console.log("A failing member preserves the Nginx result. Repeated start skips the running member.")
