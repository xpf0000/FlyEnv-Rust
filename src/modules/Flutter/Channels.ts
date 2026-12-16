import { computed, signal } from "nsh"
import type { StaticSource } from "../../components/VersionManager/Provider"

// Keep the channel in the transfer key and receipt, but show the upstream SDK version.
export function flutterChannels(source: StaticSource): StaticSource {
  const selected = signal("stable")
  const items = [{ value: "stable", title: "Stable" }, { value: "beta", title: "Beta" }]
  const catalog = computed(() => {
    const suffix = "-" + selected()
    return source.catalog().filter(row => row.version.endsWith(suffix)).map(row => {
      const displayVersion = row.version.slice(0, -suffix.length)
      return { ...row, name: "Flutter-" + displayVersion, displayVersion }
    })
  })
  return {
    channels: { items, selected, select: value => {
      if (items.some(item => item.value === value)) selected.set(value)
    } },
    catalog,
    loading: source.loading, busy: source.busy, active: source.active,
    error: source.error, transfer: source.transfer,
    enter: () => source.enter(), refresh: () => source.refresh(),
    download: row => source.download(row), uninstall: row => source.uninstall(row),
    cancel: () => source.cancel(),
  }
}
