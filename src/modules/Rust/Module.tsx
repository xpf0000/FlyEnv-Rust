import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { languageProjectModule } from "../../components/LanguageProjects/Module"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { registerMessages, t } from "../../lang/index"
import { createRustupActions } from "./RustupActions"
import { createRustupPage } from "./RustupPage"
import type { Operations } from "./Wire"

registerMessages("rust", {
  title: ["Rust Projects", "Rust项目"],
  cleanup: ["Rust was removed. Some files remain.", "已移除 Rust，仍有部分文件需要清理。"],
  bind: ["Rust version", "Rust 版本"],
})

export function createRustModule(sessions: TerminalSessions, openLicense: () => void) {
  return languageProjectModule({
    typeFlag: "rust",
    moduleType: "language",
    label: { en: "Rust", zh: "Rust" },
    icon: "rust",
    asideIcon: { size: 17 },
    asideIndex: 19,
    isService: true,
    isTray: true,
    platforms: ["macOS", "Windows"],
    capabilities: ["installations", "versions", "packageCatalog", "projectServices", "config", "logs", "terminal"],
  }, {
    openLicense, windowsInstalled: true,
    title: () => t("rust.title"),
    runtimeLabel: () => t("rust.bind"),
    editor: "RustRover",
    catalogSessions: sessions,
    managers: ["brew"],
    archiveHomepage: "https://forge.rust-lang.org/infra/other-installation-methods.html#standalone-installers",
    archiveExecutable: "bin/rustc",
    additional: (_refreshInstalled, _current, _forgetRemoved, releases) => {
      if (!releases) throw new Error("Rust release catalog is unavailable")
      const client = new ModuleClient<Installation, Operations>("rust")
      const actions = createRustupActions(client)
      const page = createRustupPage({
        read: () => client.specific("rustupCatalog", {}),
        reveal: async id => { await client.specific("rustupReveal", { id }) },
      }, releases, actions)
      return { tabs: [page.tab], pending: page.pending, dispose: page.dispose }
    },
  })
}
