// Isolate installed rows and running status in a disposable host. Keep the
// real module, source selector and toolbar composition.
import "../../App"
import { FlyEnv } from "flyenv-native"
import type { InstalledList, InstalledQuery, Service } from "../../src/bridge"

const bin = "/fixture/rustfs"
const status: Service = { state: "running", generation: 1, bin, pid: 123, error: null }
const installed: InstalledList = {
  module: "rustfs", state: "ready", issues: [], error: null,
  items: [{ bin, installDir: "/fixture", version: "1.0.7", aliases: [], inPath: false, source: "custom" }],
}
const request = FlyEnv.request.bind(FlyEnv)
FlyEnv.request = async (route, args) => {
  if (route === "rustfs.status") return JSON.stringify(status)
  if (route === "application.installed") {
    const { targets } = JSON.parse(args) as InstalledQuery
    if (targets.length === 1 && targets[0].module === "rustfs") return JSON.stringify([installed])
  }
  return request(route, args)
}
