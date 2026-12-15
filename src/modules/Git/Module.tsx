import { signal } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage from "../../components/ModulePage/Index"
import { lazyModule } from "../../core/Module/LazyService"
import { fail } from "../../core/Notification"
import { registerMessages } from "../../lang"
import { General } from "./General"
import { InstallTerminal } from "./InstallTerminal"
import type { CommandRow, Detection, Operations, Source } from "./Wire"

registerMessages("git", {
  installBy: ["Installation", "安装方式"],
  confirm: ["OK", "确定"],
  official: ["Official", "官方"],
})

export function createGitModule() {
  return lazyModule({
    typeFlag: "git", moduleType: "other", label: { en: "Git", zh: "Git" },
    icon: "github", asideIcon: { size: 30 }, asideIndex: 21, isService: false,
    isTray: false, platforms: ["macOS"], capabilities: ["terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("git")
    const detection = signal<Detection>()
    const rows = signal<CommandRow[]>([])
    const source = signal<Source>("official")
    const checking = signal(false)
    const fetching = signal(false)
    const checkingAfterInstall = signal(false)
    let pending: Promise<boolean> | undefined
    let afterInstall: Promise<boolean> | undefined

    const choose = (value: Source) => {
      const managers = detection()?.managers
      if (value === "official" || managers?.[value]) source.set(value)
    }
    const refresh = (): Promise<boolean> => {
      if (!current()) return Promise.resolve(false)
      if (pending) return pending
      checking.set(true)
      return pending = (async () => {
        try {
          const next = await client.specific("checkInstalled", {})
          if (!current()) return false
          detection.set(next)
          if (source() !== "official" && !next.managers[source() as "brew" | "port"])
            source.set("official")
          if (!next.installed) return true
          checking.set(false)
          fetching.set(true)
          const diagnostics = await client.specific("check", { generation: next.generation })
          if (!current()) return false
          rows.set(diagnostics)
          return true
        } catch (error) {
          if (current() && !(error instanceof BackendError && error.code === "superseded")) fail(error)
          return false
        } finally {
          pending = undefined
          if (current()) {
            checking.set(false)
            fetching.set(false)
          }
        }
      })()
    }
    const refreshAfterInstall = () => {
      if (afterInstall) return afterInstall
      checkingAfterInstall.set(true)
      const next = pending ? pending.then(refresh) : refresh()
      return afterInstall = next.finally(() => {
        afterInstall = undefined
        if (current()) checkingAfterInstall.set(false)
      })
    }
    const terminal = new InstallTerminal(client, refreshAfterInstall, current)
    const state = { detection, rows, source, checking, fetching, checkingAfterInstall, refresh, choose, terminal }
    const tabs = [{ id: "git", title: () => "Git", page: () => <General state={state} /> }]
    return {
      initialize: refresh,
      page: () => <ModulePage id="git-tabs" tabs={tabs} selected="git" onChange={() => {}} />,
      inUse: terminal.active,
      dispose: () => terminal.dispose(),
    }
  })
}
