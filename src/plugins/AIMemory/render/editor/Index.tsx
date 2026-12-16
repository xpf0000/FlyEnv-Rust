// Direct port of plugins/ai-memory/render/MemoryEditor.vue (c39c72d).
import { batch, cleanup, computed, Image, signal, Text, View, type Signal } from "nsh"
import { Button } from "nsh/base"
import { button, Check, ChoiceField } from "../../../../components/UI"
import ArrowRight from "../../../../../assets/icons/element-plus/ArrowRight.svg"
import { MEMORY_TYPES, type MemoryView } from "../../shared"
import type { MemoryTarget } from "../controller"
import { MemoryT as T } from "../lang"
import { MemoryManager as manager } from "../manager"
import { Action, Field, FormDialog, Label, TimeField, writeBlocked } from "./Fields"
import { Operation } from "./Operation"
import { bodyLimit, bytes, draftValue, loadDraft, sourceKinds, validDraft, type Form } from "./model"

export { Archive, Delete, Operation } from "./Operation"
export { writeBlocked } from "./Fields"

function Advanced(p: { draft: Signal<Form>; tried: boolean }) {
  const draft = p.draft
  const error = (value: string) => p.tried && !value.trim() ? T("required") : ""
  const update = (values: Partial<Form>) => draft.update(form => ({...form,...values}))
  const source = (values: Partial<Form["source"]>) => update({source: {...draft().source,...values}})
  return <View class="pt-4 pb-6">
    <View class="flex-row gap-4">
      <View class="min-w-0 flex-1">
        <Label name="type">
          <ChoiceField id="memory-type" fill dropdown label={T("type")} value={draft().type}
            items={MEMORY_TYPES.map(value => ({value,title:T(value)}))}
            onChange={value => update({type:value as Form["type"]})} />
        </Label>
      </View>
      <View class="min-w-0 flex-1">
        <Field id="memory-topic" name="topic" max={160} placeholder="topicHelp" value={draft().topic}
          onChange={topic => update({topic})} />
      </View>
    </View>
    <View class="flex-row gap-4">
      <View class="min-w-0 flex-1">
        <Field id="memory-tags" name="tags" value={draft().tags} onChange={tags => update({tags})} />
      </View>
      <View class="min-w-0 flex-1">
        <Label name="sourceKind">
          <ChoiceField id="memory-source-kind" fill dropdown label={T("sourceKind")} value={draft().source.kind}
            items={sourceKinds.map(value => ({value,title:T(value)}))}
            onChange={value => source({kind:value as Form["source"]["kind"]})} />
        </Label>
      </View>
    </View>
    <View class="flex-row gap-4">
      <View class="min-w-0 flex-1">
        <Field id="memory-source-agent" name="sourceAgent" max={120} value={draft().source.agent}
          required error={error(draft().source.agent)} onChange={agent => source({agent})} />
      </View>
      <View class="min-w-0 flex-1">
        <Field id="memory-source-description" name="sourceDescription" max={600} value={draft().source.description}
          required error={error(draft().source.description)} onChange={description => source({description})} />
      </View>
    </View>
    <View class="flex-row gap-4">
      <View class="min-w-0 flex-1">
        <Field id="memory-source-uri" name="sourceUri" max={2048} value={draft().source.uri ?? ""}
          onChange={uri => source({uri})} />
      </View>
      <View class="min-w-0 flex-1">
        <TimeField id="memory-expires" name="expiresAt" value={draft().expires} onChange={expires => update({expires})} />
      </View>
    </View>
    <View class="flex-row gap-4">
      <View class="min-w-0 flex-1">
        <TimeField id="memory-occurred" name="occurredAt" value={draft().occurred} onChange={occurred => update({occurred})} />
      </View>
      <View class="flex-1" />
    </View>
    <View class="h-8 justify-center self-start">
      <Check compact label={T("pinned")} checked={draft().pinned} onChange={pinned => update({pinned})} />
    </View>
  </View>
}

export function Editor(p: {
  target: MemoryTarget; current?: MemoryView; independent?: boolean
  onClose(): void; onSaved(id?: string): void
}) {
  const target = {...p.target}
  const independent = !!p.independent
  const base = signal(p.current)
  const draft = signal(loadDraft(p.current, T("manualSource")))
  const advanced = signal(false)
  const tried = signal(false)
  const submitted = signal(false)
  const validationError = signal("")
  const request = signal<string>()
  const bodyTooLarge = computed(() => bytes(draft().content) > bodyLimit)
  const error = (value: string) => tried() && !value.trim() ? T("required") : ""
  const update = (values: Partial<Form>) => draft.update(form => ({...form,...values}))
  let open = true
  cleanup(() => { open = false })

  function saved() {
    if (!open) return
    const id = manager.mutationFor(request())?.result?.data?.id ?? base()?.id
    p.onClose()
    p.onSaved(id)
  }
  async function reloadLatest() {
    const current = base()
    const pending = request()
    if (!current || manager.detailBusy || writeBlocked()) return
    const response = await manager.get(target, current.id)
    if (!open || pending !== request()) return
    if (response.data) {
      const latest = response.data
      batch(() => {
        base.set(latest)
        draft.set(loadDraft(latest,T("manualSource")))
        tried.set(false)
        validationError.set("")
        submitted.set(false)
        request.set(undefined)
      })
    } else validationError.set(T(response.error_code ?? response.outcome))
  }
  async function save() {
    if (writeBlocked() || !open) return
    tried.set(true)
    validationError.set("")
    const form = draft()
    const current = base()
    const value = draftValue(form)
    if (current && !form.reason.trim()) { validationError.set(T("required")); return }
    if (!validDraft(value)) {
      validationError.set(T(bodyTooLarge() ? "bodyTooLarge" : "invalid_input"))
      if (!form.source.agent.trim() || !form.source.description.trim()) advanced.set(true)
      return
    }
    submitted.set(true)
    const flight = current
      ? manager.save(target, value, current, form.reason)
      : manager.mutate(target, "store", {...value,...(independent ? {create_project:true} : {})})
    const id = manager.mutation?.input.request_id
    request.set(id)
    const response = await flight
    if (manager.mutationFor(id) && response.outcome === "success") saved()
  }

  return <FormDialog id="memory-editor" title={base() ? T("edit") : T("newMemory")} width={720}
    onClose={p.onClose} saveID="memory-save" onSave={() => void save()}>
    <View>
      <Field name="memoryTitle" id="memory-title" required error={error(draft().title)} max={120}
        value={draft().title} onChange={title => update({title})} onSubmit={() => void save()} />
      <Field name="summary" id="memory-summary" required error={error(draft().summary)} max={600} rows={2}
        value={draft().summary} onChange={summary => update({summary})} placeholder="summaryHelp" />
      <Field name="content" id="memory-content" required error={bodyTooLarge() ? T("bodyTooLarge") : error(draft().content)}
        value={draft().content} onChange={content => update({content})} rows={8} placeholder="contentHelp" />
      <If when={!!base()}>
        <Field name="reason" id="memory-reason" required error={error(draft().reason)} max={600}
          value={draft().reason} onChange={reason => update({reason})} placeholder="reasonHelp" onSubmit={() => void save()} />
      </If>
      <View class="border-y border-form-border/60">
        <Button testID="memory-advanced" accessibilityLabel={T("moreOptions")} accessibilityState={{expanded:advanced()}}
          class="flex-row h-12 items-center justify-between pr-2 hover:bg-primary/5 active:opacity-70 focus-visible:outline"
          onPress={() => advanced.update(value => !value)}>
          <Text class="text-[13px] font-medium text-dialog-foreground">{T("moreOptions")}</Text>
          <Image src={ArrowRight} class={"size-3 tint-dialog-foreground" + (advanced() ? " rotate-90" : "")} />
        </Button>
        <If when={advanced()}><Advanced draft={draft} tried={tried()} /></If>
      </View>
      <If when={!!validationError()}>
        <View testID="memory-validation" class="mt-4 px-4 py-2 rounded bg-error-alert">
          <Text class="text-base leading-6 text-error-label">{validationError()}</Text>
        </View>
      </If>
      <If when={submitted() || manager.mutation?.result?.outcome === "unknown"}>
        <View class="mt-4"><Operation requestId={request()} onResolved={saved} /></View>
      </If>
      <If when={submitted() && manager.mutationFor(request())?.result?.outcome === "conflict" && !!base()}>
        <View class="mt-3 self-start">
          <Action id="memory-reload-latest" label={T("reloadLatest")} busy={manager.detailBusy}
            onPress={() => void reloadLatest()} />
        </View>
      </If>
    </View>
  </FormDialog>
}
