import { signal } from "nsh"
import type { AppModules, ModuleDefinition, StartupGroupMenu } from "../../core/AppModules"
import { t } from "../../lang/index"
import type { GroupModel } from "./Model"
import type { Group } from "./Wire"

export function createGroupPower(
  model: GroupModel,
  registry: () => AppModules,
  report: (error: string) => void,
): StartupGroupMenu & {
  startIfStopped(interactive: boolean): Promise<boolean>
  automaticState(): { ready: boolean; prepare?(): Promise<void> }
} {
  const acting = signal(false)
  const visible = () => registry().isVisible("startup-group")
  const named = () =>
    visible() &&
    model.groups().find((g) => g.id === model.defaultId() && g.items.length > 0)
  const legacy = () =>
    registry()
      .navigation()
      .filter((m) => m.groupControl && m.service && m.participatesInGroup?.() !== false)
  const snapshotMissing = () => visible() && !model.hasSnapshot()
  const groupRunning = (group: Group) => group.items.some((item) => model.state(item) === "running")
  const groupExecuting = (group: Group) => group.items.some((item) => model.state(item) === "executing")
  const running = () => {
    if (snapshotMissing()) return false
    const group = named()
    return group
      ? groupRunning(group)
      : legacy().some((m) => m.service!.running())
  }
  const disabled = () => {
    if (acting() || (visible() && (model.busy() || model.loading()))) return true
    if (snapshotMissing()) return false
    const group = named()
    return group
      ? groupExecuting(group)
      : legacy().some(m => m.service!.fetching?.()) || legacy().every(m => m.service!.disabled())
  }
  // Lazy service controls are clickable before the first scan. That is
  // not evidence of an installed version or of a stopped service. Only
  // initialize the legacy group when opt-in startup actually needs it.
  const scanned = signal(new Map<ModuleDefinition, boolean>())
  const preparing = new Set<ModuleDefinition>()
  const automaticState = () => {
    if (snapshotMissing() || acting() || (visible() && (model.loading() || model.busy())))
      return { ready: false }
    const group = named()
    if (group) return { ready: !groupExecuting(group) }
    const members = legacy()
    const known = scanned()
    const pending = members.filter(m => !known.has(m))
    if (pending.length) return {
      ready: false,
      async prepare() {
        await Promise.all(pending.map(async m => {
          if (preparing.has(m) || scanned().has(m)) return
          preparing.add(m)
          let ok = false
          try {
            ok = (await m.initialize?.()) !== false
          } catch {
            // Other successfully scanned services retain their own status.
          } finally {
            scanned.update(previous => new Map(previous).set(m, ok))
            preparing.delete(m)
          }
        }))
      },
    }
    return {
      ready: !members.some(m => m.service!.fetching?.()) &&
        members.some(m => (known.get(m) || m.service!.initialized?.()) && !m.service!.disabled()),
    }
  }
  const runGroup = async (group: Group, interactive: boolean) => {
    const ok = await model.run(group.id, groupRunning(group) ? "stop" : "start", undefined, interactive)
    const problems = model.results().filter(
      (row) => row.groupId === group.id && (row.outcome === "invalid" || row.outcome === "failed"),
    )
    if (problems.length)
      report(problems.map((row) => row.id + " · " + (row.error || t("groupInvalid"))).join("\n"))
    return ok && !problems.length
  }
  const execute = async (interactive: boolean, automatic: boolean) => {
    if (disabled()) return false
    acting.set(true)
    try {
      // Reopen the routing decision after the asynchronous store read.
      if (visible() && !(await model.load(true))) throw new Error(model.error() || t("operationFailed"))
      if (automatic && running()) return true
      const group = named()
      if (group) return await runGroup(group, interactive)
      const modules = legacy()
      const initialized = await Promise.allSettled(modules.map((m) => m.initialize?.()))
      if (automatic && running()) return true
      const action = running() ? "stop" : "start"
      const outcomes = await Promise.allSettled(
        modules.map(async (m, i) => {
          if (m.participatesInGroup?.() === false) return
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
  }
  return {
    running,
    disabled,
    automaticState,
    warm: () => visible() ? model.load(true) : Promise.resolve(true),
    groups: () => visible() ? model.groups().map((group) => ({
      id: group.id,
      name: group.name,
      color: group.color,
      running: groupRunning(group),
      disabled: acting() || model.busy() || model.loading() || !group.items.length || groupExecuting(group),
    })) : [],
    async toggleNamed(id) {
      if (!visible() || acting() || model.busy() || model.loading()) return false
      acting.set(true)
      try {
        if (!(await model.load())) throw new Error(model.error() || t("operationFailed"))
        const group = visible() && model.groups().find((item) => item.id === id)
        if (!group || !group.items.length || groupExecuting(group)) return false
        return await runGroup(group, true)
      } catch (error) {
        report(String(error))
        return false
      } finally {
        acting.set(false)
      }
    },
    label: (tooltip = false) => {
      if (snapshotMissing()) return t("groupTitle")
      const group = named()
      return group
        ? t(tooltip ? "groupDefaultTooltip" : "groupDefaultControl", { name: group.name })
        : t(tooltip ? "groupVisibleTooltip" : "groupVisibleControl")
    },
    toggle: (interactive = true) => execute(interactive, false),
    startIfStopped: interactive => execute(interactive, true),
  }
}
