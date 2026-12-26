import { cleanup, mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action, Field } from "../../src/components/UI"
import { applyAppearance } from "../../src/theme"
import { createHostsModule } from "../../src/modules/Hosts/Module"
import { createTomcatSites } from "../../src/modules/Tomcat/Sites"
import { projectCreation } from "../../src/modules/PHP/Create/Page"
import { Creation } from "../../src/modules/PHP/Create/Controller"
import { ModuleClient } from "../../src/bridge/ModuleClient"

// Start at the successful Composer receipt. The dialog, lazy Site owner,
// PHP scan, site editor and Rust save/apply calls are production code.
function Probe() {
  applyAppearance("light", "blue", undefined, "vs-dark")
  const path = signal("")
  const hostPage = signal(false)
  let refreshDuringSave = false
  const state = new Creation()
  const hosts: ReturnType<typeof createHostsModule> = createHostsModule(async () => {
    const result = await new ModuleClient("php").scanReport([], false)
    if (result.error) throw result.error
    return result.items
  }, {
    running: () => false, installed: id => refreshDuringSave && id === "nginx" ? undefined : false,
    owner: () => undefined, refresh() { if (refreshDuringSave) hosts.tick?.() },
  }, () => creator, () => createTomcatSites(async () => {
    if (refreshDuringSave) await new ModuleClient("tomcat").scan([], false)
  }, () => {}))
  const creator: ReturnType<typeof projectCreation> = projectCreation(hosts.fromProject, hosts.projectEditor, state)
  const done = () => {
    // The same PHP receipt can originate in either Site project group.
    if (hostPage()) creator.fromSite()
    state.open("Laravel")
    state.change({ dir: path(), version: "12.*" })
    state.phase.set("created")
  }
  const Workspace = creator.tab.page
  const Site = hosts.page!
  cleanup(() => { creator.dispose(); hosts.dispose?.() })
  return <View class="flex-1 p-6 gap-3 bg-background">
    <View class="h-9 flex-row gap-2">
      <Field id="dir" placeholder="Fixture" value={path()} onChange={path.set} />
      <Action id="done" label="Laravel" onPress={done} />
      <Action id="invalidate" label="Refresh on save" onPress={() => { refreshDuringSave = true }} />
      <Action id="sites" label="Site" onPress={async () => {
        if (await hosts.initialize?.()) hostPage.set(true)
      }} />
    </View>
    <If when={hostPage()} else={<Workspace />}><Site /></If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
