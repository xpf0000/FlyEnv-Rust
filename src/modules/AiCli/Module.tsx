import { signal } from "nsh"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import ModulePage, { type ModuleTab } from "../../components/ModulePage/Index"
import { lazyModule } from "../../core/Module/LazyService"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { catalog, type AiCliId } from "./Catalog"
import { createAiConfig } from "./Config"
import { AiCliService } from "./Service"
import { AiCliSessions, createSessions } from "./Sessions"
import { createMcp } from "./Mcp"
import { kimiLogs } from "./Logs"
import { createPlugins } from "./Plugins"
import { createSkills } from "./Skills"
import { createStats } from "./Stats"
import { createTask } from "./Task"
import { serviceText } from "./lang"
import type { ConfigPath, Operations } from "./Wire"

export function createAiCliModules() {
  return [
    define({ typeFlag: "kimi", capabilities: ["terminal", "config", "logs"] }),
    define({ typeFlag: "claudeCode", capabilities: ["terminal", "config"] }),
    define({ typeFlag: "codex", capabilities: ["terminal", "config"] }),
    define({ typeFlag: "openCode", capabilities: ["terminal", "config"] }),
    define({ typeFlag: "antigravity", capabilities: ["terminal", "config"] }),
    define({ typeFlag: "copilotCli", capabilities: ["terminal", "config"] }),
  ]
}

function define(meta: { typeFlag: AiCliId; capabilities: ("terminal" | "config" | "logs")[] }) {
  const id = meta.typeFlag
  const info = catalog[id]
  return lazyModule({
    ...meta, moduleType: "aiCoding", label: { en: info.label, zh: info.label },
    icon: info.icon, asideIcon: { size: info.iconSize, contain: id === "openCode" }, asideIndex: info.asideIndex,
    isService: false, isTray: false, platforms: ["macOS"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>(id)
    const task = createTask(id, current)
    const version = signal("")
    const files = signal<ConfigPath[]>([])
    const loading = signal(false)
    const tab = signal("service")
    let pending: Promise<boolean> | undefined
    function refresh(force = true): Promise<boolean> {
      if (!current() || task.active()) return Promise.resolve(false)
      if (pending) return pending
      loading.set(true)
      return pending = Promise.allSettled([
        client.specific("checkInstalled", {force}),
        client.specific("getConfigPath", {}),
      ]).then(([status, paths]) => {
        if (!current()) return false
        if (status.status === "fulfilled") version.set(status.value)
        else fail(status.reason)
        if (paths.status === "fulfilled") files.set(paths.value)
        else fail(paths.reason)
        return status.status === "fulfilled" && paths.status === "fulfilled"
      }).finally(() => {
        pending = undefined
        if (current()) loading.set(false)
      })
    }
    const skills = id === "antigravity" || id === "copilotCli" ? createSkills(id, current) : undefined
    const plugins = id === "codex" || id === "claudeCode" ? createPlugins(id, current, task) : undefined
    const stats = id === "openCode" ? createStats(current) : undefined
    const mcp = createMcp(id, client, current)
    const config = createAiConfig(id, client, current, refresh, loading, files)
    const sessions = createSessions(id, {
      current,
      list: () => client.specific("listSessions", {}),
      remove: ids => client.specific("deleteSessions", { ids }),
      async launch(request) {
        if (request.mode === "export") {
          if (id !== "kimi" || !task.start(size => client.specific("exportSession", {
            session: request, terminal: { ...size, confirmed: !size.resumeOnly },
          }), () => { void sessions.refresh() })) throw new Error(t("busy"))
        } else if (!await client.specific("launchSession", request)) throw new Error(t("operationFailed"))
      },
    })
    const buttons = { cancel: task.cancel, confirm: task.confirm, terminal: task.terminal }
    const tabs: ModuleTab[] = [
      { id: "service", title: () => t("service"), page: () =>
        <AiCliService id={id} version={version()} installed={!!version()} loading={loading()}
          installing={task.active()} installEnd={task.finished()} {...buttons}
          refresh={() => void refresh()} install={() => {
            if (!loading()) task.start(size => client.specific("openTerminal", {
              ...size, confirmed: !size.resumeOnly,
            }), () => { void refresh() })
          }} /> },
      { id: "config", title: () => t("config"), page: config.page },
      { id: "sessions", title: () => serviceText("common.session.list"), page: () =>
        <AiCliSessions model={sessions} installing={task.active()} installEnd={task.finished()} {...buttons} /> },
      { id: "mcp", title: () => "MCP", page: mcp.page },
    ]
    if (id === "kimi") tabs.splice(2, 0, kimiLogs(client))
    if (plugins) tabs.splice(3, 0, { id: "plugins", title: () => t("aiPlugins.title"), page: plugins.page })
    if (skills) tabs.push({ id: "skills", title: skills.title, page: skills.page })
    if (stats) tabs.push(...stats.tabs)
    return {
      page: () => <ModulePage id={id + "-tabs"} tabs={tabs} selected={tab()} onChange={tab.set} />,
      initialize: () => refresh(false),
      dirty: () => config.dirty() || !!skills?.dirty(),
      inUse: () => task.active() || config.inUse() || sessions.inUse() || mcp.inUse() || !!skills?.inUse() || !!plugins?.inUse() || !!stats?.inUse() || loading(),
      dispose() { skills?.dispose(); plugins?.dispose(); stats?.dispose(); task.dispose(); sessions.dispose(); mcp.dispose(); config.dispose() },
    }
  })
}
