import { signal, untracked } from "nsh"

export function versionTabs(hasSources: boolean, check: "firstScan" | "pageEntry" = "firstScan") {
  const tab = signal("service")
  let awaitingSelection = check === "firstScan"
  let loaded = false
  const scanned = (bin: string) => {
    loaded = true
    if (!awaitingSelection) return
    awaitingSelection = false
    if (!bin && hasSources) tab.set("versions")
  }
  return {
    tab,
    scanned,
    // A startup group or switch can finish discovery before the first mount.
    // Check the saved choice on entry, never on later reactive updates.
    enter(selection: () => string) {
      awaitingSelection = true
      if (loaded) scanned(untracked(selection))
    },
    choose(id: string) {
      awaitingSelection = false
      tab.set(id)
    },
  }
}
