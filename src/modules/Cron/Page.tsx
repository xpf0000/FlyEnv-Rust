import { platform, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog, Editor as TextEditor, Input } from "nsh/base"
import { Action, ChoiceField, Empty, confirm, faint, font, outline, row, Toggle } from "../../components/UI"
import { t } from "../../lang"
import { cronText as tr } from "./lang"
import type { Draft, Job, Record as JobRun, Removal, Snapshot, SystemTasks, Target } from "./Wire"

type Read<T> = () => T
type State<T> = Read<T> & { set(value: T): void }
type Editor = { value: Draft; original?: Job; revision: string; dirty: boolean }
type History = { name: string; records: JobRun[] }
export interface CronPageModel {
  filters(): { value:string; title:string }[]
  filter(): string
  changeFilter(value:string): void
  snapshot: Read<Snapshot | undefined>
  busy: Read<boolean>
  error: Read<string>
  draft: State<Editor | null>
  history: State<History | null>
  systemTasks: Read<SystemTasks | null>
  loadSystem(): Promise<boolean>
  load(): Promise<boolean>
  open(job?: Job): void
  update(patch: Partial<Draft>): void
  save(applySystem?: boolean): Promise<boolean>
  toggle(job: Job, revision: string): Promise<boolean>
  remove(target: Removal): Promise<boolean>
  run(target: Target, name: string): Promise<boolean>
  openHistory(job: Job): Promise<boolean>
}

const supportsSystem = platform.os === "macos" || platform.os === "linux"

const fieldClass = "w-full min-h-8 rounded border border-input bg-background px-2 text-sm text-foreground focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"

function EditTask(p: { model: CronPageModel }) {
  const editing = () => p.model.draft()
  const close = async () => {
    if (p.model.busy()) return
    if (editing()?.dirty && !(await confirm(tr("edit"), t("discard")))) return
    if (!p.model.busy()) p.model.draft.set(null)
  }
  const title = () => tr(editing()?.original ? "edit" : "add")
  const save = async () => {
    const current = editing()
    if (!current || p.model.busy()) return
    const affectsSystem = !!(current.original?.systemRegistered || current.original?.draft.enabled || current.value.enabled)
    if (affectsSystem && !await confirm(tr(current.value.enabled ? "confirmApply" : "confirmDisable"), current.value.name + " · " + current.value.schedule)) return
    if (editing() === current && !p.model.busy()) await p.model.save(affectsSystem)
  }
  return (
    <Dialog open accessibilityLabel={title()} backdropClass="bg-overlay" closeOnBackdropPress={false}
      closeOnEscape={false} onCancel={() => void close()}
      style={{ width: Math.min(580, windowSize().width - 36) }}
      class="m-auto rounded-lg border border-border bg-card p-4">
      <View class="gap-3">
        <Text class="text-base font-semibold text-foreground">{title()}</Text>
        <Each of={["name", "schedule", "workDir", "description"] as const} key={name => name}>
          {name => <View class="gap-1">
            <Text class={font}>{tr(name())}</Text>
            <Input testID={"cron-" + name()} disabled={p.model.busy()} class={fieldClass}
              accessibilityLabel={tr(name())}
              value={editing()?.value[name()] ?? ""} onChange={({ value }) => p.model.update({ [name()]: value })} />
          </View>}
        </Each>
        <View class="gap-1">
          <Text class={font}>{tr("command")}</Text>
          <View class="h-24 overflow-hidden rounded border border-input bg-background">
            <TextEditor testID="cron-command" accessibilityLabel={tr("command")} readOnly={p.model.busy()}
              value={editing()?.value.command ?? ""} onChange={({ value }) => p.model.update({ command: value })}
              softWrap class="flex-1" />
          </View>
        </View>
        <If when={supportsSystem}>
          <View class={row + " justify-between"}>
            <Text class={font}>{tr("scheduleEnabled")}</Text>
            <Toggle id="cron-enabled" label={tr("scheduleEnabled")} checked={!!editing()?.value.enabled}
              disabled={p.model.busy()} onChange={() => p.model.update({enabled: !editing()?.value.enabled})} />
          </View>
        </If>
        <If when={!!p.model.error()}><Text class="text-sm text-destructive">{p.model.error()}</Text></If>
        <View class={row + " justify-end"}>
          <Action id="cron-edit-cancel" label={t("cancel")} disabled={p.model.busy()} onPress={() => void close()} />
          <Action id="cron-save" label={t("save")} disabled={p.model.busy() || (!supportsSystem && !!editing()?.value.enabled)}
            primary onPress={() => void save()} />
        </View>
      </View>
    </Dialog>
  )
}

function RunOutput(p: { history: History; close: () => void }) {
  return (
    <Dialog open accessibilityLabel={tr("history")} backdropClass="bg-overlay" onOpenChange={({ open }) => { if (!open) p.close() }}
      style={{ width: Math.min(660, windowSize().width - 36) }}
      class="m-auto rounded-lg border border-border bg-card p-4">
      <View class="gap-3">
        <Text class="text-base font-semibold text-foreground">{p.history.name + " · " + tr("history")}</Text>
        <Scroll class="h-[300px]">
          <View class="gap-2">
            <If when={!p.history.records.length}><Empty label={tr("noHistory")} /></If>
            <Each of={p.history.records} key={run => run.id}>
              {run => <View class={outline + " gap-1 p-3"}>
                <Text class={font}>{tr("exit", { code: run().exitCode }) + " · " + tr("duration", { ms: run().duration })}</Text>
                <If when={!!run().output}><Text class="font-mono text-sm text-foreground">{run().output}</Text></If>
                <If when={!!run().error}><Text class="font-mono text-sm text-destructive">{run().error}</Text></If>
                <If when={!!run().recordError}><Text class="text-sm text-destructive">{run().recordError}</Text></If>
              </View>}
            </Each>
          </View>
        </Scroll>
        <View class={row + " justify-end"}><Action id="cron-history-close" label={t("close")} onPress={p.close} /></View>
      </View>
    </Dialog>
  )
}

function Task(p: { job: Job; model: CronPageModel }) {
  const target = () => ({ id: p.job.id, revision: p.model.snapshot()?.revision ?? "" })
  const remove = async () => {
    const selected = target()
    const scheduled = p.job.systemRegistered || p.job.draft.enabled
    if (await confirm(t("remove"), tr(scheduled ? "confirmRemoveScheduled" : "confirmRemove", {name:p.job.draft.name})))
      await p.model.remove({...selected, applySystem: scheduled})
  }
  const toggle = async () => {
    const original = p.job
    const revision = target().revision
    if (await confirm(tr(original.draft.enabled ? "confirmDisable" : "confirmApply"), original.draft.name + " · " + original.draft.schedule))
      await p.model.toggle(original, revision)
  }
  const when = (millis: number) => new Date(millis).toLocaleString()
  return <View class={outline + " gap-2 p-3"}>
    <View class={row + " justify-between flex-wrap"}>
      <View class="min-w-0 flex-1 gap-1">
        <Text testID={"cron-name-" + p.job.id} class="text-sm font-semibold text-foreground">{p.job.draft.name}</Text>
        <Text class={faint}>{p.job.hostId ? tr("selectSite", { id: p.job.hostId }) : tr("global")}</Text>
      </View>
      <View class={row + " flex-wrap"}>
        <If when={supportsSystem}>
          <Action id={"cron-toggle-" + p.job.id} label={tr(p.job.draft.enabled ? "disable" : "enable")}
            disabled={p.model.busy()} onPress={() => void toggle()} />
        </If>
        <Action id={"cron-run-" + p.job.id} label={tr("run")} disabled={p.model.busy()} onPress={() => void p.model.run(target(), p.job.draft.name)} />
        <Action id={"cron-history-" + p.job.id} label={tr("history")} disabled={p.model.busy()} onPress={() => void p.model.openHistory(p.job)} />
        <Action id={"cron-edit-" + p.job.id} label={tr("editAction")} disabled={p.model.busy() || (!supportsSystem && p.job.draft.enabled)} onPress={() => p.model.open(p.job)} />
        <Action id={"cron-remove-" + p.job.id} label={t("remove")} disabled={p.model.busy() || (!supportsSystem && p.job.draft.enabled)} onPress={() => void remove()} />
      </View>
    </View>
    <Text class="font-mono text-sm text-foreground">{p.job.draft.schedule}</Text>
    <If when={p.job.systemRegistered}><Text class={faint}>{tr("registered")}</Text></If>
    <If when={!!p.job.lastRunTime}><Text class={faint}>{tr("last") + " · " + when(p.job.lastRunTime ?? 0)}</Text></If>
    <If when={!!p.job.nextRunTime}><Text class={faint}>{tr("next") + " · " + when(p.job.nextRunTime)}</Text></If>
    <If when={!!p.job.systemError}><Text class="text-sm text-destructive">{p.job.systemError}</Text></If>
  </View>
}

export function Page(p: { model: CronPageModel }) {
  const model = p.model
  const jobs = () => model.snapshot()?.jobs ?? []
  const system = signal(false)
  const select = (next: boolean) => {
    if (model.busy() || next === system()) return
    system.set(next)
    if (next) void model.loadSystem()
  }
  return <View testID="cron-jobs" class="min-w-0 flex-1 gap-3">
    <View class={row + " flex-wrap"}>
      <If when={supportsSystem}>
        <Action id="cron-local" label={tr("localJobs")} disabled={model.busy() || !system()} onPress={() => select(false)} />
        <Action id="cron-system" label={tr("systemTasks")} disabled={model.busy() || system()} onPress={() => select(true)} />
      </If>
      <If when={!system() && !!model.filters().length}>
        <View class="w-[204px]"><ChoiceField dropdown fill id="cron-site-filter" label={tr("select")}
          value={model.filter()} items={model.filters()} disabled={model.busy()} onChange={model.changeFilter} /></View>
      </If>
      <If when={!system()}><Action id="cron-add" label={tr("add")} primary={!jobs().length} disabled={model.busy() || !model.snapshot()} onPress={() => model.open()} /></If>
      <Action id="cron-refresh" label={t("refresh")} disabled={model.busy()} onPress={() => void (system() ? model.loadSystem() : model.load())} />
      <If when={!supportsSystem}><Text class={faint}>{tr("scheduler")}</Text></If>
    </View>
    <If when={!system() && !!model.snapshot()?.warning}><Text class={faint}>{model.snapshot()?.warning}</Text></If>
    <If when={!!model.error() && !model.draft()}><Text class="text-sm text-destructive">{model.error()}</Text></If>
    <Scroll class="min-h-0 flex-1">
      <View class="gap-2">
        <If when={system()} else={<View class="gap-2">
        <If when={!jobs().length && !model.busy() && !model.error()}><Empty label={tr("noJobs")} /></If>
        <Each of={jobs()} key={job => job.id}>{job => <Task job={job()} model={model} />}</Each>
        </View>}>
          <If when={!!model.systemTasks() && !model.systemTasks()!.tasks.length}><Empty label={tr("noSystem")} /></If>
          <Each of={model.systemTasks()?.tasks ?? []} key={item => item.id}>
            {item => <View testID={"cron-system-" + item().id} class={outline + " gap-1 p-3"}>
              <Text class={font}>{item().name}</Text>
              <Text class={faint}>{item().isFlyEnv ? tr("managed") : tr("external")}</Text>
              <Text class="select-text font-mono text-sm text-foreground">{item().schedule + "  " + item().command}</Text>
              <If when={!!item().nextRunTime}><Text class={faint}>{tr("next") + " · " + new Date(item().nextRunTime).toLocaleString()}</Text></If>
            </View>}
          </Each>
        </If>
      </View>
    </Scroll>
    <If when={!!model.draft()}><EditTask model={model} /></If>
    <If when={!!model.history()}><RunOutput history={model.history()!} close={() => model.history.set(null)} /></If>
  </View>
}
