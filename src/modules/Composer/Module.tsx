import { platform } from "nsh"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { combinedVersions } from "../../components/VersionManager/Combined"
import { registerMessages, t } from "../../lang"

const Composer = {
  typeFlag: "composer",
  label: "Composer",
  capabilities: ["installations", "versions", "packageCatalog"],
} as const

registerMessages("composer", {
  php: ["PHP Version", "PHP版本"],
  column: ["PHP Version", "php版本"],
  system: ["Use default PHP version", "使用默认PHP版本"],
  cleanup: ["Composer was removed. Some files remain.", "已移除 Composer，仍有部分文件需要清理。"],
})

export function createComposerTab(sessions: TerminalSessions, current: () => boolean, php: () => Installation[]) {
  return combinedVersions({
    ...Composer,
    homepage: "https://getcomposer.org/download/",
    static: platform.os !== "windows",
    managers: ["brew"],
    interpreters: {
      title: () => t("composer.php"),
      column: () => t("composer.column"),
      system: () => t("composer.system"),
      versionLabel: version => "php-" + version,
      options: () => php().map(item => ({
        version: item.version, bin: item.bin, command: item.phpBin ?? item.installDir + (platform.os === "windows" ? "\\php.exe" : "/bin/php"),
      })),
      reveal: id => FlyEnv.revealAliasInterpreter(id),
    },
  }, sessions, current)
}
