import { signal, untracked } from "nsh"
import { BackendError, type Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { FtpService, type User } from "../../components/Ftp/Service"
import ModulePage from "../../components/ModulePage/Index"
import { lazyModule } from "../../core/Module/LazyService"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Action, Operations, State } from "./Wire"

registerMessages("ftpSrv", {
  refresh: ["Saved, but the FTP account list could not be refreshed.", "已保存，但无法刷新 FTP 账户列表。"],
  folder: ["Folder doesn't exist, please try again", "目录不存在，请重试"],
  stale: ["FTP accounts changed. Try again.", "FTP 账户已更改，请重试。"],
  disconnected: ["Account removed. Stop FTP to close remaining sessions.", "账户已删除，请停止 FTP 以关闭剩余连接。"],
})

export function createFtpSrvModule() {
  return lazyModule({
    typeFlag: "ftp-srv", moduleType: "ftpServer", label: { en: "ftp-srv", zh: "ftp-srv" },
    icon: "ftp", asideIcon: { size: 20 }, asideIndex: 15, asideSwitch: true,
    isService: true, isTray: true, platforms: ["macOS"], capabilities: [],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("ftp-srv")
    const state = signal<State>({ users: [], port: 21, running: false, revision: "", addresses: [] })
    const busy = signal(false)
    const running = () => state().running
    let generation = 0
    let checking = false
    function report(error: unknown) {
      if (!current()) return
      const code = error instanceof BackendError ? error.code : ""
      notify(code === "directory" ? "ftpSrv.folder" : code === "stale" ? "ftpSrv.stale" :
        code === "disconnect" ? "ftpSrv.disconnected" : "operationFailed", undefined, true)
    }
    async function refresh(saved = false) {
      const turn = ++generation
      try {
        const result = await client.specific("state", {})
        if (turn === generation && current()) state.set(result)
        return current()
      } catch (error) {
        if (turn === generation && current()) {
          state.set({ ...state(), users: [], revision: "" })
          if (saved) notify("ftpSrv.refresh", undefined, true)
          else report(error)
        }
        return false
      }
    }
    async function status() {
      const turn = generation
      checking = true
      try {
        const value = await client.specific("running", {})
        if (turn === generation && current() && value !== running()) state.set({ ...state(), running: value })
        return current()
      } catch (error) { report(error); return false }
      finally { checking = false }
    }
    async function update(operation: () => Promise<boolean>, control = false) {
      if (!current() || busy()) return false
      busy.set(true)
      ++generation
      try {
        let ok = false
        try { ok = await operation() }
        catch (error) {
          if (current() && !await refresh()) await status()
          report(error)
          if (!control && error instanceof BackendError && error.code === "directory") throw error
          return false
        }
        if (!current()) return false
        const loaded = await refresh(ok && !control)
        if (!loaded) await status()
        if (!ok) report(undefined)
        if (ok && control && loaded) notify("success")
        return ok && (loaded || control)
      } finally {
        if (current()) busy.set(false)
      }
    }
    const control = (action: Action) => update(() => client.specific("control", {action}),true)
    const target = (item: User) => ({ user:item.user, revision:state().revision })
    const tabs = [{id:"service",title:() => t("service"),page:() => {
      untracked(() => { void refresh() })
      return <FtpService pure={false} busy={busy()} disabled={busy()} running={running()}
        users={state().users} addresses={state().addresses} port={state().port}
        control={action => void control(action)}
        password={() => client.specific("password",{})}
        save={(item,editing) => update(() => client.specific("save",{ item,editing,revision:state().revision })).catch((error: unknown) => {
          if (error instanceof BackendError && error.code === "directory") return "directory" as const
          throw error
        })}
        remove={item => update(() => client.specific("remove",target(item)))}
        open={item => client.specific("open",target(item))} />
    }}]
    return {
      page: () => <ModulePage id="ftp-srv-tabs" tabs={tabs} selected="service" onChange={() => {}} />,
      initialize: status, groupControl: control, monitor: running,
      tick: () => { if (running() && !checking && !busy()) void status() },
      service: { fetching: busy, running, disabled: busy, disabledReason: () => busy() ? "busy" : undefined,
        toggle: () => { void control(running() ? "stop" : "start") } },
      inUse: () => running() || busy(),
      dispose: () => { ++generation; state.set({ ...state(), users: [] }) },
    }
  })
}
