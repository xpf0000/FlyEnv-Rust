import { platform } from "nsh"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import { registerMessages, t } from "../../lang"
import { originalJavaVersion } from "./Version"

registerMessages("java", {
  cleanup: ["Java was removed. Some files remain.", "已移除 Java，仍有部分文件需要清理。"],
  title: ["Java Projects", "Java 项目"],
  bind: ["Java version", "Java 版本"],
})

type Options = Parameters<typeof languageProjectModule>[1]

export function createJavaModule(sessions: TerminalSessions, openLicense: () => void,
  sdkman: NonNullable<Options["sdkman"]>, additional: NonNullable<Options["additional"]>) {
  return languageProjectModule({
    typeFlag: "java",
    moduleType: "language",
    label: { en: "Java", zh: "Java" },
    icon: "java",
    asideIcon: { size: 20 },
    asideIndex: 18,
    isService: true,
    isTray: true,
    capabilities: ["installations", ...(platform.os !== "windows" ? ["versions" as const] : []),
      ...(platform.os !== "windows" ? ["packageCatalog" as const] : []),
      "projectServices", "config", "logs"],
  }, {
    openLicense,
    title: () => t("java.title"),
    editor: "IntelliJ",
    runtimeLabel: () => t("java.bind"),
    serviceTitle: "JAVA",
    originalNoteVersion: originalJavaVersion,
    ...(platform.os !== "windows" ? {
      catalogSessions: sessions,
      portPresenceOnly: true,
      archiveHomepage: "https://learn.microsoft.com/en-us/java/openjdk/download",
      archiveLayout: {
        display: (key: string) => ({ name: key, displayVersion: key.slice(key.lastIndexOf("-") + 1) }),
        matches: (dir: string, bin: string, key: string) => {
          const suffix = platform.os === "macos" ? "/Contents/Home" : ""
          return dir.endsWith("/java/packages/static-" + key + suffix) && bin === dir + "/bin/java"
        },
      },
      sdkman,
    } : {}),
    additional,
  })
}
