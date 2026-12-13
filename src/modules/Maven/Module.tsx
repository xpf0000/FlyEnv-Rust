import type { ExtraSource } from "../../components/VersionManager/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { combinedVersions } from "../../components/VersionManager/Combined"

const Maven = {
  typeFlag: "maven",
  label: "Maven",
  capabilities: ["installations", "packageCatalog"],
} as const

export function createMavenTab(
  sessions: TerminalSessions, current: () => boolean,
  createSdkman?: (refreshInstalled: () => Promise<boolean>) => ExtraSource,
) {
  return combinedVersions({
    ...Maven,
    homepage: "https://maven.apache.org/",
    selectable: true,
    sdkman: createSdkman,
  }, sessions, current)
}
