// MemoryOperation.vue and the archive/forget branches of Index.vue.
import { cleanup, effect, Image, signal, Text, untracked, View } from "nsh"
import { Button, Popover } from "nsh/base"
import { button } from "../../../../components/UI"
import { icon } from "../../../../components/UI/icons"
import type { MemoryView } from "../../shared"
import type { MemoryTarget } from "../controller"
import { MemoryManager as manager } from "../manager"
import { MemoryT as T } from "../lang"
import { Action, Field, FormDialog, writeBlocked } from "./Fields"

export function Operation(p: { global?: boolean; requestId?: string; onResolved(): void }) {
  const operation = () => p.global ? manager.mutation : manager.mutationFor(p.requestId)
  const running = () => operation()?.status === "running"
  const result = () => operation()?.result
  const outcome = () => result()?.outcome ?? ""
  const warning = () => outcome() === "unknown" || outcome() === "partial"
  const color = () => running() ? "text-muted-foreground" : warning() ? "text-brew-warning" : "text-error-label"
  const visible = () => running() || (!!result() && !["success", "already_deleted"].includes(outcome()))
  const messages = () => [result()?.error_code, ...(result()?.warnings ?? []).map(w => w.code)]
    .filter((key): key is string => !!key).map(T).join("\n")
  async function retry() {
    const id = operation()?.input.request_id
    if (!id || running()) return
    const response = await manager.retryMutation()
    if (manager.mutationFor(id) && ["success", "already_deleted"].includes(response.outcome)) p.onResolved()
  }
  return <If when={visible()}>
    <View testID="memory-operation" accessibilityLiveRegion="polite" class={"rounded mb-4 px-4 py-2 gap-1 " +
      (running() ? "bg-muted" : warning() ? "bg-brew-warning/10" : "bg-error-alert")}>
      <Text class={"text-base leading-6 " + color()}>{T(running() ? "running" : outcome() || "failed")}</Text>
      <If when={!!messages()}><Text class={"text-sm leading-[21px] " + color()}>{messages()}</Text></If>
      <If when={["unknown","partial","failed","busy"].includes(outcome())}>
        <Button testID="memory-operation-retry" accessibilityLabel={T("retry")} onPress={() => void retry()}
          disabled={running()} class={button + " h-6 self-start px-0.5 hover:bg-primary/10"}>
          <Text class="text-sm text-primary">{T("retry")}</Text>
        </Button>
      </If>
    </View>
  </If>
}

type RecordProps = {
  target: MemoryTarget
  current: MemoryView
  onSaved(id?: string): void
}

export function Archive(p: RecordProps & { onClose(): void }) {
  // Capture the same record and revision that were on screen at open.
  const target = {...p.target}
  const current = p.current
  const reason = signal("")
  const error = signal("")
  const request = signal<string>()
  let open = true
  cleanup(() => { open = false })
  function resolved() {
    if (!open) return
    p.onClose()
    p.onSaved(current.id)
  }
  async function archive() {
    if (writeBlocked()) return
    if (!reason().trim()) { error.set(T("required")); return }
    const flight = manager.archive(target, current, reason())
    const id = manager.mutation?.input.request_id
    request.set(id)
    const response = await flight
    if (manager.mutationFor(id) && response.outcome === "success") resolved()
  }
  return <FormDialog id="memory-archive" title={T("archive")} width={480}
    onClose={p.onClose} saveID="memory-archive-save" onSave={() => void archive()}>
    <View>
      <Field name="reason" required id="memory-archive-reason" value={reason()} max={600} error={error()}
        onChange={reason.set} />
      <Operation requestId={request()} onResolved={resolved} />
    </View>
  </FormDialog>
}

function sameTarget(a: MemoryTarget, b: MemoryTarget) {
  if ("projectId" in a) return "projectId" in b && a.projectId === b.projectId
  if ("projectId" in b || a.scope !== b.scope) return false
  return a.scope === "global" || (b.scope === "project" && a.project_path === b.project_path)
}

export function Delete(p: RecordProps & { onRequest?(id: string): void }) {
  const selected = signal<{ target: MemoryTarget; current: MemoryView }>()
  const visible = () => {
    const snapshot = selected()
    return !!snapshot && !writeBlocked() && p.current === snapshot.current && sameTarget(p.target,snapshot.target)
  }
  effect(() => {
    const current = p.current, target = p.target, blocked = writeBlocked()
    const snapshot = untracked(selected)
    if (snapshot && (blocked || current !== snapshot.current || !sameTarget(target,snapshot.target))) {
      selected.set(undefined)
    }
  })
  async function forget() {
    const row = selected()
    if (!row || !visible()) return
    selected.set(undefined)
    const flight = manager.forget(row.target, row.current)
    const id = manager.mutation?.input.request_id
    if (id) p.onRequest?.(id)
    const response = await flight
    if (manager.mutationFor(id) && ["success","already_deleted","partial"].includes(response.outcome))
      p.onSaved(row.current.id)
  }
  return <Popover placement="left" offset={12} open={visible()}
    onOpenChange={({open}) => selected.set(open && !writeBlocked() ? {target:{...p.target},current:p.current} : undefined)}
    popupClass="w-[320px] rounded border border-form-border bg-popover dark:bg-editor p-3 shadow-md"
    trigger={
      <Button testID="memory-delete" accessibilityLabel={T("forget")} disabled={writeBlocked()}
        class={button + " flex-row gap-1.5 min-h-[30px] py-1.5 px-[9px] rounded-[5px] border border-memory-danger/20 hover:border-memory-danger/40 hover:bg-memory-danger/5"}>
        <Image src={icon("Delete")} class="size-[13px] tint-memory-danger" />
        <Text class="text-[11px] leading-[15.4px] text-memory-danger">{T("forget")}</Text>
      </Button>
    }>
    <View class="gap-2">
      <View class="flex-row items-center gap-1.5">
        <Image src={icon("QuestionFilled")} class="size-3.5 tint-brew-warning" />
        <Text class="flex-1 text-base leading-[22.4px] text-dialog-foreground">{T("deleteWarning")}</Text>
      </View>
      <View class="flex-row justify-end gap-2">
        <Action id="memory-delete-cancel" small label={T("cancel")} onPress={() => selected.set(undefined)} />
        <Action id="memory-delete-confirm" small primary label={T("forget")} disabled={!visible()} onPress={() => void forget()} />
      </View>
    </View>
  </Popover>
}
