import { mount, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Window } from "nsh/desktop"
import { AppModules, buildNavigation, type ModuleDefinition } from "../../src/core/AppModules"
import { groups, modules } from "../../src/navigation"

function verify() {
  const require = (condition: boolean, label: string) => {
    if (!condition) throw new Error(label)
  }
  const item = (id: string, index = 0): ModuleDefinition => ({
    typeFlag: id, moduleType: "other", label: { en: id, zh: id },
    icon: "module", asideIndex: index, isService: false, page: () => <Text>{id}</Text>,
  })
  const nginx: ModuleDefinition = { ...item("nginx", 2), page: undefined, moduleType: "webServer", icon: "declared-icon" }
  const registry = new AppModules("macOS", buildNavigation([{ ...item("apache", 1), moduleType: "webServer" },
    { ...item("caddy", 3), moduleType: "webServer" }, { ...item("frankenphp", 4), moduleType: "webServer" },
    { ...item("tomcat", 4), moduleType: "webServer" }, nginx,
    { ...item("consul", 3), moduleType: "serviceGovernance" }, { ...item("etcd", 3), moduleType: "serviceGovernance" },
    { ...item("rnacos", 4), moduleType: "serviceGovernance" }]))
  require(registry.get("nginx")?.icon === "declared-icon", "feature owns metadata")
  require(registry.all().filter(e => e.moduleType === "webServer").map(e => e.typeFlag).join() ===
    "apache,nginx,caddy,frankenphp,tomcat,httpserver", "web group order")
  require(registry.all().filter(e => e.moduleType === "serviceGovernance").map(e => e.typeFlag).join() ===
    "consul,etcd,rnacos,temporal,temporal-cli", "service governance order")
  const ordered = groups.flatMap((group) => modules.filter((entry) =>
    entry.group === group.id && (!entry.platforms || entry.platforms.includes("macOS")))
    .sort((a,b) => group.id === "webServer" ? (a.asideIndex ?? 0) - (b.asideIndex ?? 0) : 0))
  require(registry.all().filter(e => !["nginx", "apache", "caddy", "frankenphp", "tomcat", "consul", "etcd", "rnacos"].includes(e.typeFlag)).map((e) => e.typeFlag).join() === ordered.map((e) => e.id).join(), "catalog order and platform")
  require(registry.select("nginx") && !registry.selected()?.page, "unmigrated placeholder")
  require(!registry.select("missing") && registry.activeId() === "nginx", "unknown selection")
  registry.register({ ...item("windows-tool"), platforms: ["Windows"] })
  require(!registry.get("windows-tool") && !registry.select("windows-tool"), "platform")
  let disposed = 0
  registry.register({ ...item("third-tool"), dispose: () => { disposed++ } })
  require(registry.select("third-tool") && !registry.selected()?.service, "non-service tool")
  let duplicate = false
  try { registry.register(item("third-tool")) } catch { duplicate = true }
  require(duplicate, "duplicate typeFlag")
  registry.reset("nginx")
  registry.select("third-tool")
  require(registry.remove("third-tool") && disposed === 1 && registry.activeId() === registry.navigation()[0].typeFlag, "active removal")
  let invalid = false
  try { registry.register({ ...item("invalid-duplicate"), capabilities: ["logs","logs"] }) } catch { invalid = true }
  require(invalid && !registry.get("invalid-duplicate"), "invalid declaration was published")
  registry.select("nginx")
  registry.applyVisibility({ nginx: false })
  require(registry.activeId() === registry.navigation()[0].typeFlag && !registry.select("nginx"), "hidden current fallback")
  require(!!registry.get("nginx"), "hiding a module preserves its resource owner")
  const settings = { ...item("settings"), moduleType: "settings" }
  registry.register(settings)
  registry.select("settings")
  registry.applyVisibility({ settings: false, nginx: false })
  require(registry.activeId() === "settings", "settings stays available")
  const sorted = new AppModules("Linux", [item("last", 9), item("first", 1)])
  require(sorted.all()[0].typeFlag === "first", "asideIndex")
  require(sorted.remove("first") && sorted.remove("last") && !sorted.selected(), "empty registry")

}
function RegistryProbe() {
  const result = signal("Ready")
  return <View>
    <Button testID="exercise-registry" onPress={() => {
      try { verify(); result.set("Registry contracts passed") }
      catch (error) { result.set(String(error)) }
    }}><Text>Run</Text></Button>
    <Text>{result()}</Text>
  </View>
}
mount(() => <Window id="main">{RegistryProbe}</Window>)
