import { cleanup, mount, View } from "nsh"
import { Window } from "nsh/desktop"
import { Action } from "../../src/components/UI"
import { versionsTab } from "../../src/modules/Nodejs/Versions/Index"

function Probe() {
  const { tab, state } = versionsTab(async () => true, async () => {})
  const version = "24.14.0"
  // Keep the actual Node page and its VersionRow. Only supply the inputs
  // normally returned by discovery, the remote catalog and progress polling.
  state.enter = () => {
    state.local.set({ root: "", versions: [], warnings: [], arm: true, legacyBinding: false, legacyCurrent: null })
    state.catalog.set(["25.0.0", version])
  }
  cleanup(state.dispose)
  const show = (percent: number | null) => {
    state.tasks.set({
      [version]: { state: percent === 100 ? "installing" : "downloading", percent, error: null, warning: null },
    })
  }
  return (
    <View class="flex-1 bg-background">
      {tab.page()}
      <View class="flex-row items-center gap-4">
        <Action id="unknown" label="Unknown" onPress={() => show(null)} />
        <Action id="received" label="Started" onPress={() => show(0)} />
        <Action id="known" label="Partial" onPress={() => show(25)} />
        <Action id="finish" label="Complete" onPress={() => show(100)} />
      </View>
    </View>
  )
}

mount(() => <Window id="main">{Probe}</Window>)
