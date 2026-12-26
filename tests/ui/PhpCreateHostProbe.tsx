import { cleanup, mount, signal, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action, Field } from "../../src/components/UI"
import { applyAppearance } from "../../src/theme"
import { createHostsModule } from "../../src/modules/Hosts/Module"
import { projectCreation } from "../../src/modules/PHP/Create/Page"
import { Creation } from "../../src/modules/PHP/Create/Controller"
import { ModuleClient } from "../../src/bridge/ModuleClient"

// Start at the successful Composer receipt. The dialog, lazy Site owner,
// PHP scan, site editor and Rust save/apply calls are production code.
function Probe() {
  applyAppearance("light", "blue", undefined, "vs-dark")
  const path = signal("")
  const hostPage = signal(false)
  const state = new Creation()
  const hosts = createHostsModule(async () => {
    const result = await new ModuleClient("php").scanReport([], false)
    if (result.error) throw result.error
    return result.items
  }, { running: () => false, installed: () => false, refresh() {} }, () => creator)
  const creator: ReturnType<typeof projectCreation> = projectCreation(hosts.fromProject, hosts.projectEditor, state)
  const done = () => {
    // A Site-originated receipt belongs to the active PHP segment.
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
      <Action id="sites" label="Site" onPress={() => hostPage.set(true)} />
    </View>
    <If when={hostPage()} else={<Workspace />}><Site /></If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
