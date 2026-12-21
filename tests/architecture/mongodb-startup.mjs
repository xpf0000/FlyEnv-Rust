// Run with Node 24. The controller stands in for the private process owner.
import assert from "node:assert/strict"
import { serviceTargets } from "../../src/core/Module/StartupTargets.ts"

const current = {bin: "/7/bin/mongod", pid: 71, state: "running"}
const target = {bin: "/8/bin/mongod", version: "8.2.9", installDir: "/8"}
const calls = []
let status = current
const controller = {
  service: () => status,
  serviceBusy: () => false,
  refreshStatus: async () => true,
  installations: () => [target],
  async serviceAction(action, bin, bound) {
    calls.push([action, bin, bound])
    status = action === "start" ? {bin, pid: 82, state: "running"} : {state: "stopped"}
    return true
  },
}
const load = async () => true
const [ordinary] = await serviceTargets(controller, load)()
await assert.rejects(ordinary.run("start"), /Another version/)
assert.deepEqual(calls, [])
const [mongo] = await serviceTargets(controller, load, {switchVersion: true})()
await mongo.run("start")
assert.equal(mongo.state(), "running")
await mongo.run("stop")
assert.equal(mongo.state(), "stopped")
await mongo.run("start")
assert.deepEqual(calls, [["start", target.bin, false], ["stop", target.bin, true], ["start", target.bin, true]])
controller.serviceAction = async () => { status = current; return true }
await assert.rejects(mongo.run("start"), /did not reach/)
console.log("MongoDB switch, wrong owner and default refusal passed")
