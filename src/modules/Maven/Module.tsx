import { platform } from "nsh"
import { registerMessages, t } from "../../lang"
import type { ExtraSource } from "../../components/VersionManager/Provider"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { combinedVersions } from "../../components/VersionManager/Combined"

registerMessages("maven", {
  loading: ["Getting available versions...", "可用版本获取中..."],
  empty: ["No available version", "无可用版本"],
  cleanup: ["Maven was removed. Some files remain.", "已移除 Maven，仍有部分文件需要清理。"],
})

const Maven = {
  typeFlag: "maven",
  label: "Maven",
  capabilities: ["installations", ...(platform.os !== "windows" ? ["versions" as const] : []), "packageCatalog"],
} as const

export function createMavenTab(
  sessions: TerminalSessions, current: () => boolean,
  createSdkman?: (refreshInstalled: () => Promise<boolean>) => ExtraSource,
) {
  return combinedVersions({
    ...Maven,
    homepage: "https://maven.apache.org/",
    runtime: true,
    localEmpty: platform.os === "macos" ? loading => t(loading ? "maven.loading" : "maven.empty") : undefined,
    static: platform.os !== "windows",
    executable: "bin/mvn",
    portPresenceOnly: true,
    sdkman: createSdkman,
  }, sessions, current)
}
