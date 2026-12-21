import { Image, openUrl, signal } from "nsh"
import { BackendError } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { icon } from "../../components/UI/icons"
import { Button } from "nsh/base"
import { Glyph, Tip } from "../../components/UI"
import { fail } from "../../core/Notification"
import { WebPanel } from "../../core/WebPanel"
import { registerMessages, t } from "../../lang"
import type { Operations } from "./Wire"

registerMessages("postgresql", {
  diagnosticsHint: ["Right-click for diagnostics", "右键查看诊断"],
  diagnostics: ["pgAdmin diagnostics", "pgAdmin 诊断"],
  openPanel: ["Open pgAdmin 4", "打开 pgAdmin 4"],
  stopPanel: ["Stop pgAdmin 4", "停止 pgAdmin 4"],
  openingPanel: ["Opening pgAdmin 4…", "正在打开 pgAdmin 4…"],
  installingPanel: ["Installing pgAdmin 4 in its private environment…", "正在私有环境中安装 pgAdmin 4…"],
  selectPython: ["Install a compatible Python 3.9–3.13 to open pgAdmin.", "请先安装 Python 3.9–3.13 再打开 pgAdmin。"],
  invalidPanel: ["pgAdmin returned an invalid local address.", "pgAdmin 返回了无效的本机地址。"],
  browserError: ["Could not open pgAdmin in the browser. Open it again to retry.", "浏览器未能打开 pgAdmin，请重新打开。"],
  "pgadmin-main": ["pgAdmin log", "pgAdmin 日志"],
  "pgadmin-stdout": ["pgAdmin output", "pgAdmin 输出"],
  "pgadmin-stderr": ["pgAdmin errors", "pgAdmin 错误"],
})

export function createPgAdmin(client: ModuleClient<Installation, Operations>, current: () => boolean, browse = openUrl) {
  const web = new WebPanel({
    open: async () => {
      try {
        return await client.specific("pgAdminOpen", {})
      } catch (cause) {
        if (cause instanceof BackendError && ["python", "pythonVersion"].includes(cause.code)) {
          throw new Error(t("postgresql.selectPython"))
        }
        throw cause
      }
    },
    status: () => client.specific("pgAdminStatus", {}),
  }, current, "postgresql", url => {
    const m = /^http:\/\/127\.0\.0\.1:(\d{4})$/.exec(url)
    return !!m && Number(m[1]) >= 5050 && Number(m[1]) <= 5070
  }, browse)
  const running = signal(false)
  const stopping = signal(false)
  let epoch = 0
  let checking = false
  const refresh = async () => {
    if (checking) return
    const request = epoch
    checking = true
    try {
      const state = await client.specific("pgAdminStatus", {})
      if (request === epoch) running.set(state.phase === "running")
    } catch (error) {
      if (current() && request === epoch) fail(error)
    } finally {
      checking = false
    }
  }
  return {
    opening: web.opening, running, stopping,
    open: async () => { await web.open(); if (current()) await refresh() },
    stop: async () => {
      if (stopping()) return
      ++epoch
      web.dispose()
      stopping.set(true)
      try {
        await client.specific("pgAdminStop", {})
        running.set(false)
      } catch (error) {
        if (current()) fail(error)
      } finally {
        stopping.set(false)
      }
    },
    tick: () => { void web.tick(); if (running()) void refresh() },
    dispose: () => { ++epoch; web.dispose() },
  }

}

export function PgAdminButton(p: {panel: ReturnType<typeof createPgAdmin>; diagnostics(): void}) {
  const label = () => t(p.panel.opening() ? "postgresql.openingPanel" : "postgresql.openPanel")
  return <Button testID="postgresql-pgadmin-open" class="group ml-[10px] size-8 items-center justify-center"
    accessibilityLabel={label()} tooltip={<Tip text={label() + " · " + t("postgresql.diagnosticsHint")} />}
    onContextMenu={p.diagnostics}
    disabled={p.panel.opening() || p.panel.stopping()} onPress={() => void p.panel.open()}>
    <If when={p.panel.opening()} else={<Glyph name="http" success size={20} />}>
      <Image src={icon("icon_refresh")} class="size-5 animate-spin tint-success" />
    </If>
  </Button>
}
