// FlyEnv c39c72d plugins/ntp-server/render/Logs.vue
import { effect, signal, View } from "nsh"
import type { ModuleClient } from "../../../bridge/ModuleClient"
import { LogView } from "../../../components/Log"
import { Segments } from "../../../components/UI"
import { fail } from "../../../core/Notification"
import { errorLogName, serviceLogName } from "../config"
import { t } from "./lang"

export function Logs(p: { client: ModuleClient; busy: boolean }) {
  const logName = signal(serviceLogName)
  const revision = signal(0)
  let previous = p.busy
  effect(() => {
    const busy = p.busy
    // A first startup can create the log after the viewer checked its existence.
    if (previous && !busy) revision.update(value => value + 1)
    previous = busy
  })
  return <Each of={[{ name: logName(), revision: revision() }]} key={item => item.name + ":" + item.revision}>
    {entry => {
      const kind = entry().name
      return <LogView editorId={"ntp-log-" + kind} label={t(kind === serviceLogName ? "serviceLog" : "startupErrors")}
        header={<View class="pt-2 px-2 pb-1">
          <Segments id="ntp-logs" joined onCard items={[
            { value: serviceLogName, title: t("serviceLog") },
            { value: errorLogName, title: t("startupErrors") },
          ]} value={kind} onChange={name => logName.set(name)} />
        </View>}
        read={cursor => p.client.readLog(kind, cursor)}
        reveal={() => p.client.revealLog(kind)}
        clear={cursor => p.client.clearConfirmedLog(kind, cursor)} fail={fail} />
    }}
  </Each>
}
