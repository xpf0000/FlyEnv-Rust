import { mount, signal, Text, View } from "nsh"
import { Window } from "nsh/desktop"
import { BackendError } from "../../src/bridge"
import { Action } from "../../src/components/UI"
import { LegacySiteImport } from "../../src/modules/Hosts/LegacySiteImport"
import type { LegacySitesPreview } from "../../src/modules/Hosts/Wire"

function Probe() {
  const open = signal(false)
  const initial = signal<LegacySitesPreview | undefined>(undefined)
  const calls = signal("")
  function show(token: string, count = 1) {
    initial.set({
      token, count,
      entries: [{id:"31", name:"probe.test", status:count ? "needsReview" : "existing",
        archivedVhost:true, customRewrite:true, ambiguousVhost:false}],
    })
    open.set(true)
  }
  return <View class="flex-1 p-4 gap-3">
    <Action label="Selected backup" id="selected" onPress={() => show("selected")} />
    <Action label="Existing" id="existing" onPress={() => show("existing",0)} />
    <Action label="Changed" id="changed" onPress={() => show("changed")} />
    <Action label="Lost cancellation" id="uncertain" onPress={() => show("uncertain")} />
    <Text>{"Calls" + calls()}</Text>
    <If when={open()}>
      <LegacySiteImport initial={initial()} close={() => open.set(false)} actions={{
        async preview() { throw Error("Picker must not open twice") },
        async cancel(token) {
          calls.update(log => log + " cancel-" + token)
          initial.set(undefined)
          if (token === "uncertain") throw Error("Lost cancellation result")
          return true
        },
        async apply(token) {
          calls.update(log => log + " apply-" + token)
          initial.set(undefined)
          if (token === "changed") throw new BackendError("importConflict", "changed")
          open.set(false)
        },
      }} />
    </If>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
