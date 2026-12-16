import { computed, ref } from "vue"
import { BrewStore, BrewSetup } from "./adapters.mjs"
export { BrewSetup }
export function Setup(flag) {
  const store = BrewStore()
  if (store.LibUse[flag] !== "brew") throw Error("Expected stale Static selection to reset")
  const state = store.module(flag)
  const unexpected = () => {
    throw Error("No package changes")
  }
  window.probe.brew = state
  return {
    xtermDom: ref(),
    checkBrew: ref(!!window.Server.BrewCellar),
    fetching: computed(() => state.brewFetching),
    tableData: computed(() => state.brew),
    handleBrewVersion: unexpected,
    installBrew: unexpected,
    copyCommand: unexpected,
    fetchCommand: (row) => "brew uninstall " + row.name,
  }
}
