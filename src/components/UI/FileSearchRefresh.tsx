import { View } from "nsh"
import { t } from "../../lang"
import { IconButton } from "./Buttons"

export function FileSearchRefresh(p: {
  kind: "config" | "log"
  search(): void
  refresh(): void
  searchDisabled: boolean
  refreshDisabled: boolean
  loading: boolean
}) {
  return (
    <View class="flex-row shrink-0">
      <IconButton fileTool toolWidth={52} joined="first" name="Search" label={t("search")}
        id={p.kind === "config" ? "config-search" : "log-find"}
        disabled={p.searchDisabled} onPress={p.search} />
      <IconButton fileTool toolWidth={52} joined="last" name="Refresh"
        label={t(p.kind === "config" ? "reload" : "refresh")}
        id={p.kind === "config" ? "config-reload" : "log-refresh"}
        loading={p.loading} disabled={p.refreshDisabled} onPress={p.refresh} />
    </View>
  )
}
