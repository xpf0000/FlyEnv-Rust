import { signal } from "nsh"

export function versionTabs(hasSources: boolean) {
  const tab = signal("service")
  let awaitingSelection = true
  return {
    tab,
    choose(id: string) {
      awaitingSelection = false
      tab.set(id)
    },
    scanned(bin: string) {
      if (!awaitingSelection) return
      awaitingSelection = false
      if (!bin && hasSources) tab.set("versions")
    },
  }
}
