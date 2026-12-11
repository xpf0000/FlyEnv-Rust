import { Scroll, Text, View, windowSize } from "nsh"
import { Dialog, Editor as TextEditor, Input } from "nsh/base"
import { Action, Empty, confirm, faint, font, outline, row } from "../../components/UI"
import { t } from "../../lang"
import { cronText as tr } from "./lang"
import type { Draft, Job, Record as JobRun, Snapshot, Target } from "./Wire"

type Read<T> = () => T
type State<T> = Read<T> & { set(value: T): void }
type Editor = { value: Draft; original?: Job; revision: string; dirty: boolean }
type History = { name: string; records: JobRun[] }
interface CronPageModel {
  snapshot: Read<Snapshot | undefined>
  busy: Read<boolean>
  error: Read<string>
  draft: State<Editor | null>
  history: State<History | null>
  load(): Promise<boolean>
  open(job?: Job): void
  update(patch: Partial<Draft>): void
  save(): Promise<boolean>
  remove(target: Target): Promise<boolean>
  run(target: Target, name: string): Promise<boolean>
  openHistory(job: Job): Promise<boolean>
}

const fieldClass = "w-full min-h-8 rounded border border-input bg-background px-2 text-sm text-foreground focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"

function EditTask(p: { model: CronPageModel }) {
  const editing = () => p.model.draft()
  const close = async () => {
    if (p.model.busy()) return
    if (editing()?.dirty && !(await confirm(tr("edit"), t("discard")))) return
    if (!p.model.busy()) p.model.draft.set(null)
  }
  const title = () => tr(editing()?.original ? "edit" : "add")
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
        <If when={!!p.model.error()}><Text class="text-sm text-destructive">{p.model.error()}</Text></If>
        <View class={row + " justify-end"}>
          <Action id="cron-edit-cancel" label={t("cancel")} disabled={p.model.busy()} onPress={() => void close()} />
          <Action id="cron-save" label={t("save")} disabled={p.model.busy() || !!editing()?.value.enabled}
            primary onPress={() => void p.model.save()} />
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
    if (await confirm(t("remove"), tr("confirmRemove", { name: p.job.draft.name }))) await p.model.remove(selected)
  }
  const when = (millis: number) => new Date(millis).toLocaleString()
  return <View class={outline + " gap-2 p-3"}>
    <View class={row + " justify-between flex-wrap"}>
      <View class="min-w-0 flex-1 gap-1">
        <Text testID={"cron-name-" + p.job.id} class="text-sm font-semibold text-foreground">{p.job.draft.name}</Text>
        <Text class={faint}>{p.job.hostId ? tr("selectSite", { id: p.job.hostId }) : tr("global")}</Text>
      </View>
      <View class={row + " flex-wrap"}>
        <Action id={"cron-run-" + p.job.id} label={tr("run")} disabled={p.model.busy()} onPress={() => void p.model.run(target(), p.job.draft.name)} />
        <Action id={"cron-history-" + p.job.id} label={tr("history")} disabled={p.model.busy()} onPress={() => void p.model.openHistory(p.job)} />
        <Action id={"cron-edit-" + p.job.id} label={tr("editAction")} disabled={p.model.busy() || p.job.draft.enabled} onPress={() => p.model.open(p.job)} />
        <Action id={"cron-remove-" + p.job.id} label={t("remove")} disabled={p.model.busy() || p.job.draft.enabled} onPress={() => void remove()} />
      </View>
    </View>
    <Text class="font-mono text-sm text-foreground">{p.job.draft.schedule}</Text>
    <If when={!!p.job.lastRunTime}><Text class={faint}>{tr("last") + " · " + when(p.job.lastRunTime ?? 0)}</Text></If>
    <If when={!!p.job.nextRunTime}><Text class={faint}>{tr("next") + " · " + when(p.job.nextRunTime)}</Text></If>
    <If when={!!p.job.systemError}><Text class="text-sm text-destructive">{p.job.systemError}</Text></If>
  </View>
}

export function Page(p: { model: CronPageModel }) {
  const model = p.model
  const jobs = () => model.snapshot()?.jobs ?? []
  return <View testID="cron-jobs" class="min-w-0 flex-1 gap-3">
    <View class={row + " flex-wrap"}>
      <Action id="cron-add" label={tr("add")} primary disabled={model.busy() || !model.snapshot()} onPress={() => model.open()} />
      <Action id="cron-refresh" label={t("refresh")} disabled={model.busy()} onPress={() => void model.load()} />
      <Text class={faint}>{tr("scheduler")}</Text>
    </View>
    <If when={!!model.error() && !model.draft()}><Text class="text-sm text-destructive">{model.error()}</Text></If>
    <Scroll class="min-h-0 flex-1">
      <View class="gap-2">
        <If when={!jobs().length && !model.busy() && !model.error()}><Empty label={tr("noJobs")} /></If>
        <Each of={jobs()} key={job => job.id}>{job => <Task job={job()} model={model} />}</Each>
      </View>
    </Scroll>
    <If when={!!model.draft()}><EditTask model={model} /></If>
    <If when={!!model.history()}><RunOutput history={model.history()!} close={() => model.history.set(null)} /></If>
  </View>
}
