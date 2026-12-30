import { effect, platform, untracked } from "nsh"
import { request } from "../../bridge"
import { settings } from "../../store/Preferences"
import { createAutoStart } from "./AutoStart"
import Page from "./Page"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import type { AppModules, ModuleDefinition } from "../../core/AppModules"
import { confirm } from "../../components/UI/index"
import { t } from "../../lang/index"
import { fail } from "../../core/Notification"
import { GroupModel } from "./Model"
import { createGroupPower } from "./Power"
import type { Operations } from "./Wire"

export function createStartupGroups(registry: () => AppModules, startupReady: () => boolean = () => true) {
  const client = new ModuleClient<Installation, Operations>("startup-group")
  let active = true
  const model = new GroupModel(
    {
      read: () => client.specific("groups", {}),
      save: (revision, draft, id) => client.specific("saveGroup", { revision, draft, id }),
      remove: (revision, id) => client.specific("removeGroup", { revision, id }),
      setDefault: (revision, id) => client.specific("setDefault", { revision, id }),
      reorder: (revision, ids) => client.specific("reorder", { revision, ids }),
    },
    () => registry().all(),
    () => active,
  )
  const power = createGroupPower(model, registry, fail)
  const automatic = createAutoStart({
    windows: platform.os === "windows",
    check: () => request<boolean>("settings.helperCheck"),
    start: power.startIfStopped,
    schedule(callback, ms) {
      const timer = setTimeout(callback, ms)
      return () => clearTimeout(timer)
    },
  })
  const definition: ModuleDefinition = {
    typeFlag: "startup-group",
    moduleType: "console",
    asideIndex: 1,
    icon: "switch",
    label: { en: "Startup Groups", zh: "启动组" },
    isService: false,
    isTray: false,
    capabilities: [],
    page: () => Page({ model }),
    prewarm() {
      effect(() => {
        const enabled = settings().autoStartService === true
        const modules = registry()
        if (automatic.handled() || !enabled || !startupReady() || (modules.visibility && modules.visibility.state() !== "ready")) return
        const { ready, prepare } = power.automaticState()
        const running = ready && power.running()
        untracked(() => {
          if (prepare) void prepare()
          automatic.observe(enabled, ready, running)
        })
      })
    },
    initialize: () => model.load(),
    dirty: model.dirty,
    inUse: model.busy,
    async canSetVisibility(visible) {
      if (visible) return true
      const ok = await model.stopForHide(() => confirm(t("groupTitle"), t("hideStartupGroups")))
      if (!ok && model.error()) fail(model.error())
      return ok
    },
    dispose: () => {
      automatic.dispose()
      active = false
    },
  }
  return { definition, power }
}
