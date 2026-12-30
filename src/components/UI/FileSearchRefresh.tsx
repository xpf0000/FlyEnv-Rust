import { View } from "nsh"
import { t } from "../../lang"
import { floatingActionsVisible } from "../../store/FloatingActions"
import { settings } from "../../store/Preferences"
import { IconButton } from "./Buttons"

export function FileSearchRefresh(p: {
  kind: "config" | "log"
  refreshId?: string
  mainPage?: boolean
  search(): void
  refresh(): void
  searchDisabled: boolean
  refreshDisabled: boolean
  loading: boolean
}) {
  // The bottom floating action covers the last 17pt of a main card.
  // Sheets are above it and retain their own original footer insets.
  const reserve = () => p.mainPage && floatingActionsVisible() &&
    (settings().showAIRobot !== false || settings().showTool !== false)
  return (
    <View class={"flex-row shrink-0" + (reserve() ? " mr-5" : "")}>
      <IconButton fileTool toolWidth={52} joined="first" name="Search" label={t("search")}
        id={p.kind === "config" ? "config-search" : "log-find"}
        disabled={p.searchDisabled} onPress={p.search} />
      <IconButton fileTool toolWidth={52} joined="last" name="Refresh"
        label={t(p.kind === "config" ? "reload" : "refresh")}
        id={p.refreshId ?? (p.kind === "config" ? "config-reload" : "log-refresh")}
        loading={p.loading} disabled={p.refreshDisabled} onPress={p.refresh} />
    </View>
  )
}
