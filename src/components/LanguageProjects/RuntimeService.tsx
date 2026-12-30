import { platform, Text, View } from "nsh"
import type { ServiceManagerProvider } from "../ServiceManager/Provider"
import type { Installation } from "../../bridge"
import ServiceManager from "../ServiceManager/Index"
import { installationTable } from "../ServiceManager/Installations"
import { t } from "../../lang"
import { inDesktopEnvironment } from "./RuntimeEnvironment"
import "./lang"

// ServiceManager/base.vue presents installed runtimes, with PATH and alias
// operations. A project's bound runtime is chosen in its own editor.
export function runtimeServiceTable(
  id: string, title: string, client: Parameters<typeof installationTable>[2], current: () => boolean,
  originalNoteVersion?: (version: string) => string | undefined,
) {
  const table = installationTable(id, title, client, current, { catalogSelection: true, versioned: platform.os === "macos", showHidden: true, originalNoteVersion })
  runtimeColumns(table.provider)
  return {
    ...table,
    page: () => <ServiceManager provider={table.provider} emptyState={runtimeEmpty} />,
  }
}

export function runtimeColumns(provider: ServiceManagerProvider<Installation>, local = false) {
  if (platform.os === "macos") {
    provider.issueDetails = { neutralPath: local }
    provider.inDesktopEnvironment = inDesktopEnvironment
  }
  provider.keepColumns = true
  provider.scrollActions = true
  provider.versionLabelOnly = true
  provider.announceSelection = platform.os === "macos"
  provider.commandsFirst = true
  provider.rowActions = () => []
}

export function runtimeEmpty(label = t("languageProjects.empty")) {
  return <View class="h-[60px] items-center justify-center">
    <Text class="text-sm text-muted-foreground">{label}</Text>
  </View>
}
