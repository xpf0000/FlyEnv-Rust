import type { JSX } from "nsh"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { combinedVersions } from "../../components/VersionManager/Combined"

const Maven = {
  typeFlag: "maven",
  label: "Maven",
  capabilities: ["installations", "packageCatalog"],
} as const

type ProviderPage = { page: () => JSX.Element; pending: () => boolean; dispose: () => void }

export function createMavenTab(
  sessions: TerminalSessions, current: () => boolean,
  createSdkman?: (refreshInstalled: () => Promise<boolean>) => ProviderPage,
) {
  return combinedVersions({
    ...Maven,
    homepage: "https://maven.apache.org/",
    selectable: true,
    sdkman: createSdkman,
  }, sessions, current)
}
