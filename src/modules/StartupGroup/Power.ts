import { signal } from "nsh"
import type { AppModules, GroupPower } from "../../core/AppModules"
import { t } from "../../lang/index"
import type { GroupModel } from "./Model"

export function createGroupPower(
  model: GroupModel,
  registry: () => AppModules,
  report: (error: string) => void,
): GroupPower {
  const acting = signal(false)
  const named = () =>
    registry().isVisible("startup-group") &&
    model.groups().find((g) => g.id === model.defaultId() && g.items.length > 0)
  const legacy = () =>
    registry()
      .navigation()
      .filter((m) => m.groupControl && m.service)
  const snapshotMissing = () => registry().isVisible("startup-group") && !model.hasSnapshot()
  const running = () => {
    if (snapshotMissing()) return false
    const group = named()
    return group
      ? group.items.some((item) => model.state(item) === "running")
      : legacy().some((m) => m.service!.running())
  }
  const disabled = () => {
    if (acting() || (registry().isVisible("startup-group") && (model.busy() || model.loading()))) return true
    if (snapshotMissing()) return false
    const group = named()
    return group
      ? group.items.some((item) => model.state(item) === "executing")
      : legacy().every((m) => m.service!.disabled())
  }
  return {
    running,
    disabled,
    warm: () => registry().isVisible("startup-group") ? model.load(true) : Promise.resolve(true),
    label: () => {
      if (snapshotMissing()) return t("groupTitle")
      const group = named()
      return group ? t("groupDefaultControl", { name: group.name }) : t("groupVisibleControl")
    },
    async toggle(interactive = true) {
      if (disabled()) return false
      acting.set(true)
      try {
        // Reopen the routing decision after the asynchronous store read.
        if (registry().isVisible("startup-group") && !(await model.load(true))) throw new Error(model.error() || t("operationFailed"))
        const group = named()
        if (group) {
          const ok = await model.run(group.id, running() ? "stop" : "start", undefined, interactive)
          const problems = model
            .results()
            .filter((r) => r.outcome === "invalid" || r.outcome === "failed")
          if (problems.length)
            report(
              problems.map((row) => row.id + " · " + (row.error || t("groupInvalid"))).join("\n"),
            )
          return ok && !problems.length
        }
        const modules = legacy()
        const initialized = await Promise.allSettled(modules.map((m) => m.initialize?.()))
        const action = running() ? "stop" : "start"
        const outcomes = await Promise.allSettled(
          modules.map(async (m, i) => {
            const ready = initialized[i]
            if (ready.status === "rejected") throw ready.reason
            if (ready.value === false)
              throw new Error(m.typeFlag + " · " + t("serviceStatusUnavailable"))
            if (!registry().isVisible(m.typeFlag)) return
            if (!(await m.groupControl!(action, interactive)))
              throw new Error(m.typeFlag + " · " + t("operationFailed"))
          }),
        )
        const failed = outcomes.flatMap((row) =>
          row.status === "rejected" ? [String(row.reason)] : [],
        )
        if (failed.length) report(failed.join("\n"))
        return !failed.length
      } catch (error) {
        report(String(error))
        return false
      } finally {
        acting.set(false)
      }
    },
  }
}
