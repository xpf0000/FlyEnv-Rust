import { cleanup, computed, Image, List, reduceMotion, signal, Text, View, windowSize, type InputRef } from "nsh"
import { Button, Checkbox, Dialog, Input, Sheet } from "nsh/base"
import { button, Empty, font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"

registerMessages("phpDisabled", {
  title: ["Disable Functions", "禁用函数"],
  function: ["Function", "函数"],
  empty: ["Please enter function name", "请输入函数名称"],
  duplicate: ["Function already exists", "函数已存在"],
  invalid: ["Invalid function name. Function name can only contain letters, numbers, and underscores",
    "无效的函数名称.函数名称只能包含字母、数字、下划线"],
  edit: ["Edit", "编辑"],
  delete: ["Delete", "删除"],
  remove: ["Confirm the deletion?", "确认删除?"],
  ok: ["OK", "确定"],
  success: ["Success", "操作成功"],
})

type Functions = { selected: string[]; candidates: string[] }
type Edit = { operation: "add" } | { operation: "edit" | "delete"; name: string }

interface Props {
  title: string
  close(): void
  openIni(): void
  read(): Promise<Functions>
  save(selected: string[]): Promise<void>
  saveCandidates(candidates: string[]): Promise<void>
}

const key = (suffix: string) => "php-disabled-" + suffix
const label = (name: string) => t("phpDisabled." + name)
const action = button + " h-8 border rounded px-[15px]"
const primary = action + " border-primary bg-primary hover:bg-primary-hover"
const field = "h-8 rounded border border-input px-[10px] text-sm placeholder:text-disabled focus:border-primary"
const heading = "text-sm text-muted-foreground font-semibold"

function CandidateDialog(p: {
  edit: Edit
  candidates: string[]
  busy: boolean
  cancel(): void
  commit(next: string[]): void
}) {
  const edit = p.edit
  const name = signal(edit.operation === "add" ? "" : edit.name)
  const error = signal("")
  const deleting = edit.operation === "delete"
  let composing = false
  let input: InputRef | null = null
  const submit = () => {
    if (p.busy || composing) return
    const list = p.candidates
    if (edit.operation === "delete") return p.commit(list.filter(f => f !== edit.name))
    const next = name().trim()
    if (!next) return error.set(label("empty"))
    if (edit.operation === "edit" && next === edit.name) return p.cancel()
    if (list.includes(next)) return error.set(label("duplicate"))
    if (!/^[a-zA-Z_][a-zA-Z0-9_]*$/.test(next)) return error.set(label("invalid"))
    p.commit(edit.operation === "add" ? [next, ...list] : list.map(f => f === edit.name ? next : f))
  }
  return <Dialog testID={key("dialog")} role={deleting ? "alertdialog" : "dialog"}
    accessibilityLabel={label(deleting ? "remove" : "title")}
    animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-black/50"
    closeOnBackdropPress={!p.busy} closeOnEscape={!p.busy}
    onOpen={() => input?.focus()} onOpenChange={({ open }) => { if (!open) p.cancel() }}
    class="m-auto w-[420px] p-3 rounded bg-dialog shadow-lg">
    <View class="h-3">
      <Button testID={key("dismiss")} class={button + " absolute -top-2 -right-2 size-7"}
        accessibilityLabel={t("close")} disabled={p.busy} onPress={p.cancel}>
        <Image src={icon("close")} class="size-3 tint-disabled" />
      </Button>
    </View>
    <If when={deleting} else={
      <>
        <Text class="mb-[9px] text-sm text-dialog-foreground" style={{ lineHeight: 24 }}>{label("title")}</Text>
        <Input testID={key("input")} ref={view => { input = view }} accessibilityLabel={label("title")}
          placeholder={label("title")} accessibilityDescription={error() || undefined} readonly={p.busy}
          autoCorrect={false} autoCapitalize="none" class={field + " text-dialog-foreground"}
          onCompositionChange={event => { composing = event.composing }} onBlur={() => { composing = false }}
          value={name()} onChange={({ value }) => { name.set(value); error.set("") }} onSubmit={submit} />
        <If when={!!error()}>
          <Text testID={key("problem")} class="text-xs text-destructive" style={{ lineHeight: 24 }}>{error()}</Text>
        </If>
      </>
    }>
      <View class="flex-row h-6 items-center gap-3">
        <View class="size-5 rounded-full items-center justify-center bg-brew-warning">
          <Text class="font-semibold text-sm text-dialog">!</Text>
        </View>
        <Text class="text-sm text-dialog-foreground">{label("remove")}</Text>
      </View>
    </If>
    <View class="flex-row mt-3 justify-end gap-3">
      <Button testID={key("cancel")} class={action + " border-input"} accessibilityLabel={t("cancel")}
        disabled={p.busy} onPress={p.cancel}>
        <Text class="text-sm text-dialog-foreground">{t("cancel")}</Text>
      </Button>
      <Button testID={key("confirm")} class={primary} accessibilityLabel={label("ok")}
        disabled={p.busy} onPress={submit}>
        <Text class="text-sm text-primary-foreground">{label("ok")}</Text>
      </Button>
    </View>
  </Dialog>
}

export function DisabledFunctions(p: Props) {
  const selected = signal<string[]>([])
  const candidates = signal<string[]>([])
  const search = signal("")
  const edit = signal<Edit | null>(null)
  const loading = signal(false), busy = signal(false), problem = signal("")
  const selectedSet = computed(() => new Set(selected()))
  const available = computed(() => new Set(candidates()))
  const rows = computed(() => {
    const all = [...selected(), ...candidates().filter(name => !selectedSet().has(name))]
    const query = search().trim().toLowerCase()
    return !query ? all : all.filter(name => {
      const lower = name.toLowerCase()
      return lower.includes(query) || query.includes(lower)
    })
  })
  const toggle = (name: string, enabled: boolean) => {
    if (busy() || selectedSet().has(name) === enabled) return
    selected.update(list => enabled ? [...list, name] : list.filter(item => item !== name))
  }
  let active = true
  cleanup(() => { active = false })
  const load = async () => {
    if (loading()) return
    loading.set(true)
    problem.set("")
    try {
      const result = await p.read()
      if (active) {
        selected.set([...new Set(result.selected)])
        candidates.set([...new Set(result.candidates)])
      }
    } catch (cause) {
      if (active) problem.set(cause instanceof Error ? cause.message : String(cause))
    } finally {
      if (active) loading.set(false)
    }
  }
  // Candidate edits persist independently. Only Save changes this installation's php.ini.
  const save = async (next?: string[]) => {
    if (busy() || loading() || problem()) return
    busy.set(true)
    try {
      if (next) await p.saveCandidates(next)
      else await p.save([...selected()])
      if (active) {
        if (next) candidates.set(next)
        notify("phpDisabled.success")
      }
    } catch (cause) {
      if (active) fail(cause)
    } finally {
      if (active) {
        edit.set(null)
        busy.set(false)
      }
    }
  }
  void load()
  const disabled = () => busy() || loading() || !!problem()
  const close = () => { if (!busy() && !edit()) p.close() }
  return <Sheet open side="right" accessibilityLabel={p.title}
    closeOnBackdropPress={!busy() && !edit()} closeOnEscape={!busy() && !edit()}
    onOpenChange={({ open }) => { if (!open) close() }}
    popupStyle={{ width: Math.round(windowSize().width * .75) }}
    popupClass="bg-form-nav" backdropClass="bg-black/50">
    <View class="flex-1 min-h-0" testID="php-disabled">
      <View class="h-[55px] flex-row items-center gap-3 pl-3 pr-5">
        <Button testID={key("close")} class="flex-1 min-w-0 flex-row items-center gap-3 h-8 focus-visible:outline"
          accessibilityLabel={t("close")} onPress={close} disabled={busy()}>
          <View class="size-6 items-center justify-center">
            <Image src={icon("delete")} class="size-4 tint-foreground" />
          </View>
          <Text class="flex-1 min-w-0 text-base text-foreground" style={{ numberOfLines: 1 }}>{p.title}</Text>
        </Button>
        <Button testID={key("ini")} accessibilityLabel="php.ini" class={primary} disabled={busy()} onPress={p.openIni}>
          <Text class="text-sm text-primary-foreground">php.ini</Text>
        </Button>
        <Button testID={key("save")} accessibilityLabel={t("save")} class={primary}
          disabled={disabled()} onPress={() => void save()}>
          <Text class="text-sm text-primary-foreground">{t("save")}</Text>
        </Button>
      </View>
      <View class="flex-1 min-h-0 p-3 bg-card dark:bg-background">
        <View class={panel + " shadow-md"}>
          <View class="h-[69px] px-5 flex-row items-center justify-between border-b border-border">
            <View class="group flex-row items-center w-[200px]">
              <Input testID={key("search")} class={field + " flex-1 pr-7 text-foreground"} value={search()}
                accessibilityLabel={t("search")} placeholder={t("search")}
                onChange={({ value }) => search.set(value)} autoCorrect={false} autoCapitalize="none" />
              <If when={!!search()}>
                <Button testID={key("clear")} class={button + " absolute right-1 size-5 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"}
                  accessibilityLabel={t("clear")} onPress={() => search.set("")}>
                  <Image src={icon("close")} class="size-3 tint-muted-foreground" />
                </Button>
              </If>
            </View>
            <Button testID={key("add")} class={button + " size-5"} accessibilityLabel={t("add")}
              disabled={disabled()} onPress={() => edit.set({ operation: "add" })}>
              <Image src={icon("Plus")} class="size-3.5 tint-primary" />
            </Button>
          </View>
          <View class="flex-1 min-h-0 p-5">
            <View class="flex-row items-center h-[49.2px] border-b border-border">
              <Text class={heading + " flex-1 px-3"}>{label("function")}</Text>
              <Text class={heading + " flex-1 pr-3 text-center"}>{t("status")}</Text>
              <Text class={heading + " w-[150px] text-center"}>{t("action")}</Text>
            </View>
            <If when={!!problem()}><Empty label={problem()} action={
              <Button testID={key("retry")} accessibilityLabel={t("retry")} class={primary} onPress={() => void load()}>
                <Text class="text-sm text-primary-foreground">{t("retry")}</Text>
              </Button>
            } /></If>
            <If when={!rows().length && !problem()}><Empty label={t(loading() ? "loading" : "empty")} /></If>
            <If when={!!rows().length}>
              <List testID={key("list")} accessibilityLabel={label("title")} class="flex-1 min-h-0"
                each={rows()} keyExtractor={name => name} estimatedItemSize={51.2}>
                {name => <View class="flex-row items-center h-[51.2px] border-b border-border hover:bg-accent">
                  <Text class={font + " flex-1 min-w-0 px-3"} style={{ numberOfLines: 1 }}>{name()}</Text>
                  <View class="flex-1 items-center pr-[13px]">
                    <Checkbox testID={key("check-" + name())} accessibilityLabel={name()}
                      checked={selectedSet().has(name())} disabled={busy()}
                      onChange={({ checked }) => toggle(name(), checked === true)}
                      class="group h-8 w-8 justify-center items-center focus-visible:ring-2 focus-visible:ring-ring"
                      indicatorClass="size-3.5 rounded-sm border border-input items-center justify-center group-hover:border-primary checked:bg-primary checked:border-primary transition-colors"
                      indicator={<Image src={icon("select")} class={selectedSet().has(name()) ? "size-2.5 tint-primary-foreground" : "size-2.5 opacity-0"} />} />
                  </View>
                  <View class="w-[150px] flex-row items-center justify-center gap-3">
                    <Button testID={key("edit-" + name())} class={button + " size-5"}
                      accessibilityLabel={label("edit") + " " + name()} disabled={busy()}
                      onPress={() => { if (available().has(name())) edit.set({ operation: "edit", name: name() }) }}>
                      <Image src={icon("Edit")} class="size-3.5 tint-primary" />
                    </Button>
                    <Button testID={key("delete-" + name())} class={button + " size-5"}
                      accessibilityLabel={label("delete") + " " + name()} disabled={busy()}
                      onPress={() => { if (available().has(name())) edit.set({ operation: "delete", name: name() }) }}>
                      <Image src={icon("Delete")} class="size-3.5 tint-destructive" />
                    </Button>
                  </View>
                </View>}
              </List>
            </If>
          </View>
        </View>
      </View>
      <If when={!!edit()}>
        <CandidateDialog edit={edit()!} candidates={candidates()} busy={busy()}
          cancel={() => { if (!busy()) edit.set(null) }} commit={next => void save(next)} />
      </If>
    </View>
  </Sheet>
}
