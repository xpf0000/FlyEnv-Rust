// Drive each platform's registered page, including the real provider, menus,
// service selection, removal controller and source navigation. No OS mutation.
import { mount, platform, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { FlyEnv } from "flyenv-native"
import { AppModules } from "../../src/core/AppModules"
import { createConsulModule } from "../../src/modules/Consul/Module"
import { createEtcdModule } from "../../src/modules/Etcd/Module"
import { createRnacosModule } from "../../src/modules/Rnacos/Module"
import { createTemporalModule } from "../../src/modules/Temporal/Module"
import { createTemporalCliModule } from "../../src/modules/TemporalCli/Module"
import { TerminalSessions } from "../../src/components/Terminal/Sessions"
import { Action } from "../../src/components/UI"
import { locale } from "../../src/lang"

function Probe() {
  locale.set("en")
  const sessions = new TerminalSessions(() => {})
  const windows = platform.os === "windows"
  const modules = new AppModules(windows ? "Windows" : "Linux", [
    createConsulModule(sessions), createEtcdModule(sessions), createRnacosModule(sessions),
    createTemporalModule(), createTemporalCliModule(),
  ])
  const fixtures: Record<string, string> = {
    consul: "consul", etcd: "etcd", rnacos: "rnacos", temporal: "temporal-server", "temporal-cli": "temporal",
  }
  const active = signal("")
  const bad = signal("")
  const reads = signal(0)
  const removals = signal(0)
  const version = "1.2.3"
  const state = new Map<string, { selected: string; dirs: string[]; notes: Record<string,string> }>()
  const removed = new Set<string>()
  FlyEnv.request = async (route, args) => {
    const data = JSON.parse(args)
    if (route === "application.commandEnvironment") return JSON.stringify({
      revision:"1",isolated:true,managed:[],inherited:[],completed:[],failures:[],aliases:[],refreshError:null,
    })
    const name = route === "application.installed" ? data.targets[0].module : route.split(".")[0].replace(/Preferences$/, "")
    const dir = windows ? "\\\\?\\C:\\FlyEnv Data\\app\\" + name + "\\" + version : "/srv/FlyEnv/app/" + name + "/" + version
    const bin = dir + (windows ? "\\" : "/") + fixtures[name] + (windows ? ".exe" : "")
    const token = JSON.stringify(["a".repeat(64), dir])
    const installed = !removed.has(name)
    const item = { source: "FlyEnv", version, bin, installDir: dir, aliases: [], inPath: false, inEnvironment: false }
    if (route === "application.installed") return JSON.stringify([{ module: name, items: installed ? [item] : [], issues: [] }])
    if (route === name + "Preferences.get") return JSON.stringify(state.get(name) ?? {selected:bin,dirs:[],notes:{}})
    if (route === name + "Preferences.saveChecked") {
      state.set(name, data.value)
      return JSON.stringify(data.value)
    }
    if (route === "consul.ext.pendingStorage" && data.bin === bin) return "null"
    if (route === name + ".status") return JSON.stringify({state:"stopped",pid:null,bin:null,error:null,generation:0})
    if (route === name + ".removalIdentity" && data.version === version) return JSON.stringify(token)
    if (route === name + ".catalog" || route === name + ".ext.localReleases") {
      if (route.endsWith(".catalog")) reads.update(n => n + 1)
      return JSON.stringify([{version,url:"fixture:" + name, installed,managed:installed,removalIdentity: installed ? token : undefined}])
    }
    if (route === name + ".uninstall" && data.confirmed && data.confirmation === "Force Delete" &&
        data.removalIdentity === token && data.version === version && installed) {
      removed.add(name)
      removals.update(n => n + 1)
      return JSON.stringify({removed:version})
    }
    bad.set(route)
    throw Error("Unexpected request " + route)
  }
  const open = async (name: string) => {
    const item = modules.get(name)
    const manager = !windows && !name.startsWith("temporal")
    if (!item?.page || !item.isTray || !item.groupControl || !item.startupTargets ||
      item.capabilities?.includes("packageCatalog") !== manager ||
      item.capabilities?.includes("terminal") !== manager || !await item.initialize?.()) {
      bad.set(name)
      return
    }
    active.set(name)
  }
  return <View class="flex-1 p-3">
    <View class="flex-row gap-1">
      <Each of={Object.keys(fixtures)} key={id => id}>
        {id => <Action id={"show-" + id()} label={"Show " + id()} onPress={() => { void open(id()) }} />}
      </Each>
      <Text>{platform.os + " loads " + reads() + " removals " + removals() + " unexpected " + (bad() || "none")}</Text>
    </View>
    <Each of={active() ? [active()] : []} key={id => id}>
      {id => {
        const Page = modules.get(id())!.page!
        return <View testID={"opened-" + id()} class="flex-1 min-h-0 py-5 pr-2" style={{ gap: 20 }}><Page /></View>
      }}
    </Each>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
