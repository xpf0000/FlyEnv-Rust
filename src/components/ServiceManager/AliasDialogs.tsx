import { cleanup, Clipboard, Image, List, reduceMotion, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog, Input, Popover } from "nsh/base"
import { registerMessages, t } from "../../lang"
import { button, font, Glyph, Tip } from "../UI"
import { icon } from "../UI/icons"
import { AliasInterpreter, type AliasBinding, type AliasInterpreters } from "./AliasInterpreter"
import type { InstalledVersion } from "./Provider"

registerMessages("aliasDialog", {
  edit: ["Edit", "编辑"],
  delete: ["Delete", "删除"],
  empty: ["No Data", "暂无数据"],
  confirm: ["Are you sure?", "确定执行此操作?"],
  no: ["No", "取消"],
  yes: ["Yes", "确定"],
  ok: ["OK", "确定"],
  required: ["Enter an alias.", "请输入别名。"],
  duplicate: ["This alias already exists.", "此别名已存在。"],
  copied: ["Copied to clipboard!", "已复制到剪贴板"],
  reveal: ["Show in Finder", "在访达中显示"],
})

type Alias = { id: string; name: string; path: string; interpreter?: AliasBinding | null }
const rowHeight = 49.2
const heading = "text-sm font-semibold text-muted-foreground"
const primary = button + " bg-primary hover:bg-primary-hover"
const top = () => windowSize().height * 0.15
const width = () => Math.min(600, windowSize().width - 32)

function Frame(p: {
  id: string
  title: string
  locked: boolean
  close: () => void
  children: JSX.Element
}) {
  const dismiss = () => { if (!p.locked) p.close() }
  return (
    <Dialog testID={p.id} accessibilityLabel={p.title} animation={reduceMotion() ? "none" : "fade"}
      closeOnEscape={!p.locked} closeOnBackdropPress={!p.locked}
      onOpenChange={({ open }) => { if (!open) dismiss() }}
      class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg" backdropClass="bg-black/50"
      style={{ width: width(), marginTop: top() }}>
      <View class="h-[40.5px] flex-row justify-between">
        <Text class="flex-1 text-lg text-foreground" style={{ numberOfLines: 1 }}>{p.title}</Text>
        <Button testID={p.id === "alias-list" ? "alias-close" : "alias-editor-close"}
          accessibilityLabel={t("close")} class={button + " -mr-1 -mt-2 size-7"}
          onPress={dismiss} disabled={p.locked}>
          <Image src={icon("close")} class="size-3 tint-disabled" />
        </Button>
      </View>
      {p.children}
    </Dialog>
  )
}

async function copy(name: string) {
  const status = await Clipboard.writeText(name)
  if (status === "failed") throw new Error(t("clipboardError"))
}

export function AliasDialogs(p: {
  module: string
  item: InstalledVersion
  rows: () => Alias[]
  interpreters?: AliasInterpreters
  change: (id: string | null, name: string | null, interpreter?: string | null) => Promise<boolean>
  reveal: (id: string) => Promise<void>
  close: () => void
}) {
  const busy = signal(false)
  const deleting = signal<string | null>(null)
  const removing = signal<string | null>(null)
  const editing = signal(false)
  const id = signal<string | null>(null)
  const name = signal("")
  const binding = signal<AliasBinding | null>(null)
  const touched = signal(false)
  const composing = signal(false)
  const problem = signal("")
  const copied = signal(false)
  let timer: ReturnType<typeof setTimeout> | undefined
  cleanup(() => clearTimeout(timer))
  const report = (cause: unknown) => {
    problem.set(cause instanceof Error ? cause.message : String(cause))
    copied.set(false)
  }
  const copyName = async (value: string) => {
    problem.set("")
    await copy(value)
    copied.set(true)
    clearTimeout(timer)
    timer = setTimeout(() => copied.set(false), 3500)
  }
  const edit = (row?: Alias) => {
    if (busy()) return
    problem.set("")
    copied.set(false)
    deleting.set(null)
    id.set(row?.id ?? null)
    name.set(row?.name ?? "")
    binding.set(row?.interpreter ?? null)
    touched.set(false)
    composing.set(false)
    editing.set(true)
  }
  const error = () => {
    const value = name().trim()
    if (!value) return t("aliasDialog.required")
    return p.rows().some(row => row.id !== id() && row.name === value) ? t("aliasDialog.duplicate") : ""
  }
  const change = async (key: string | null, value: string | null) => {
    if (busy()) return
    const selected = value === null ? null : binding()
    const row = selected && p.interpreters?.options().find(item =>
      item.command === selected.bin && item.version === selected.version)
    if (selected && !row) {
      problem.set(t("wrongBinary"))
      return
    }
    deleting.set(null)
    removing.set(value === null ? key : null)
    problem.set("")
    busy.set(true)
    try {
      if (await p.change(key, value, row?.bin ?? null)) editing.set(false)
    } catch (cause) {
      report(cause)
    } finally {
      removing.set(null)
      busy.set(false)
    }
  }
  const save = () => {
    if (busy() || composing()) return
    touched.set(true)
    if (!error()) void change(id(), name().trim())
  }
  const compact = () => !!p.interpreters && width() < 480
  const nameWidth = () => Math.min(120, Math.max(76, (width() - 132) / (p.interpreters ? 3 : 2)))
  const interpreterWidth = () => compact() ? 102 : 120
  const cell = () => "h-full justify-center border-r border-border/50 " + (compact() ? "px-1.5" : "px-3")
  const actionWidth = () => compact() ? 71 : 99

  function Row(r: { item: Alias }) {
    return (
      <View class="flex-row items-center border-x border-b border-border/50 hover:bg-muted"
        style={{ height: rowHeight }}>
        <View class={cell()} style={{ width: nameWidth() - 1 }}>
          <Button testID={"alias-copy-" + r.item.id} disabled={busy()}
            accessibilityLabel={t("copy") + " " + r.item.name} tooltip={<Tip text={r.item.name} />}
            class={button + " h-5 self-start max-w-full px-[3px]"} onPress={() => void copyName(r.item.name).catch(report)}>
            <Text class={font + " font-medium"} style={{ numberOfLines: 1 }}>{r.item.name}</Text>
          </Button>
        </View>
        <If when={!!p.interpreters}>
          <View class={cell()} style={{ width: interpreterWidth() }}>
            <If when={!!r.item.interpreter} else={
              <Text testID={"alias-interpreter-default-" + r.item.id} class={font}
                style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{r.item.name}</Text>
            }>
              <Button testID={"alias-interpreter-reveal-" + r.item.id} disabled={busy()}
                accessibilityLabel={t("aliasDialog.reveal") + " " + r.item.interpreter?.bin}
                tooltip={<Tip text={r.item.interpreter?.bin ?? ""} />}
                class={button + " h-5 self-start max-w-full px-[3px]"}
                onPress={() => void p.interpreters!.reveal(r.item.id).catch(report)}>
                <Text class={font + " font-medium"} style={{ numberOfLines: 1 }}>
                  {p.interpreters!.versionLabel(r.item.interpreter?.version ?? "")}
                </Text>
              </Button>
            </If>
          </View>
        </If>
        <View class={cell() + " flex-1 min-w-0"}>
          <Button testID={"alias-reveal-" + r.item.id} disabled={busy()}
            accessibilityLabel={t("aliasDialog.reveal") + " " + r.item.path} tooltip={<Tip text={r.item.path} />}
            class="h-5 w-full justify-center px-[3px] focus-visible:outline" onPress={() => void p.reveal(r.item.id).catch(report)}>
            <Text class="w-full text-sm text-primary" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{r.item.path}</Text>
          </Button>
        </View>
        <View class="flex-row items-center justify-center gap-3" style={{ width: actionWidth() }}>
          <Button class={button + " size-5"} testID={"alias-edit-" + r.item.id}
            accessibilityLabel={t("aliasDialog.edit") + " " + r.item.name}
            onPress={() => edit(r.item)} disabled={busy()}>
            <Glyph name="Edit" size={14} active />
          </Button>
          <Popover placement="bottom" offset={13} open={deleting() === r.item.id}
            onOpenChange={({ open }) => {
              if (open && !busy()) deleting.set(r.item.id)
              else if (deleting() === r.item.id) deleting.set(null)
            }}
            popupClass="w-[150px] rounded border border-border bg-popover p-3 shadow-md"
            trigger={
              <Button testID={"alias-delete-" + r.item.id} class={button + " size-5"}
                disabled={busy()} busy={removing() === r.item.id} accessibilityLabel={t("aliasDialog.delete") + " " + r.item.name}>
                <Image src={icon(removing() === r.item.id ? "icon_refresh" : "Delete")}
                  class={"size-[14px] tint-destructive" + (removing() === r.item.id && !reduceMotion() ? " animate-spin" : "")} />
              </Button>
            }>
            <View class="gap-2">
              <View class="min-h-[23px] flex-row items-center gap-1.5">
                <Image src={icon("QuestionFilled")} class="size-[14px] tint-[#e6a23c]" />
                <Text class="flex-1 text-sm text-popover-foreground">{t("aliasDialog.confirm")}</Text>
              </View>
              <View class="flex-row justify-end gap-2">
                <Button testID="alias-no" class={button + " h-6 px-3"} onPress={() => deleting.set(null)}>
                  <Text class="text-xs text-popover-foreground">{t("aliasDialog.no")}</Text>
                </Button>
                <Button testID="alias-yes" class={primary + " h-6 px-3"}
                  onPress={() => { if (deleting() === r.item.id) void change(r.item.id, null) }}>
                  <Text class="text-xs text-primary-foreground">{t("aliasDialog.yes")}</Text>
                </Button>
              </View>
            </View>
          </Popover>
        </View>
      </View>
    )
  }

  return (
    <>
      <Frame id="alias-list" title={p.module + "-" + p.item.version + " " + t("alias")}
        locked={busy() || editing()} close={p.close}>
        <Button testID="alias-add" class={primary + " mb-2 h-6 w-9"} accessibilityLabel={t("add")}
          disabled={busy()} onPress={() => edit()}>
          <Image src={icon("Plus")} class="size-3 tint-primary-foreground" />
        </Button>
        <View class="flex-row items-center border border-border/50" style={{ height: rowHeight }}>
          <View class={cell()} style={{ width: nameWidth() - 1 }}><Text class={heading}>{t("alias")}</Text></View>
          <If when={!!p.interpreters}>
            <View class={cell()} style={{ width: interpreterWidth() }}>
              <Text class={heading}>{p.interpreters!.column?.() ?? p.interpreters!.title()}</Text>
            </View>
          </If>
          <View class={cell() + " flex-1 min-w-0"}><Text class={heading}>{t("path")}</Text></View>
          <View class="items-center" style={{ width: actionWidth() }}><Text class={heading}>{t("action")}</Text></View>
        </View>
        <If when={p.rows().length > 0} else={
          <View class="h-[60px] items-center justify-center border-x border-border/50">
            <Text class="text-sm text-muted-foreground">{t("aliasDialog.empty")}</Text>
          </View>
        }>
          <List testID="alias-rows" each={p.rows()} keyExtractor={row => row.id} estimatedItemSize={rowHeight}
            style={{ height: Math.min(p.rows().length * rowHeight, Math.max(rowHeight, windowSize().height - top() - 172)) }}>
            {item => <Row item={item()} />}
          </List>
        </If>
        <Text testID="alias-copied" class="absolute right-4 top-[57px] text-sm text-success">{copied() ? t("aliasDialog.copied") : ""}</Text>
        <If when={!!problem() && !editing()}>
          <Text testID="alias-list-error" class="mt-2 select-text text-sm text-destructive" style={{ numberOfLines: 2 }}>{problem()}</Text>
        </If>
      </Frame>
      <If when={editing()}>
        <Frame id="alias-editor" title={t(id() ? "aliasDialog.edit" : "add")}
          locked={busy() || composing()} close={() => { problem.set(""); editing.set(false) }}>
          <View class={"mx-[10px] mt-[5px] mb-[21px] rounded-lg bg-form-panel px-5 pb-10 " +
            (p.interpreters ? "pt-[35px]" : "pt-10")}>
            <If when={!!p.interpreters}>
              <AliasInterpreter provider={p.interpreters!} binding={binding()} disabled={busy()}
                change={next => { problem.set(""); binding.set(next) }} />
            </If>
            <Input testID="alias-name" accessibilityLabel={t("alias")} placeholder={t("alias")}
              accessibilityDescription={touched() ? error() : undefined}
              value={name()} readonly={busy()} autoCapitalize="none" autoCorrect={false}
              onChange={({ value }) => { problem.set(""); name.set(value); touched.set(true) }}
              onCompositionChange={event => composing.set(event.composing)} onBlur={() => composing.set(false)}
              class={"h-[42px] text-sm text-foreground placeholder:text-muted-foreground " +
                (touched() && error() ? "border-b-2 border-form-error" : "border-b border-form-line hover:border-b-2 focus:border-b-2 focus:border-success")}
            />
          </View>
          <If when={!!problem()}>
            <Text testID="alias-save-error" class="mb-2 select-text text-sm text-destructive" style={{ numberOfLines: 3 }}>{problem()}</Text>
          </If>
          <View class="flex-row justify-end gap-3">
            <Button testID="alias-cancel" disabled={busy()} onPress={() => { problem.set(""); editing.set(false) }}
              class={button + " h-8 border border-border px-[15px]"}>
              <Text class={font + " font-medium"}>{t("cancel")}</Text>
            </Button>
            <Button testID="alias-save" disabled={busy()} busy={busy()} onPress={save}
              class={primary + " h-8 min-w-[52px] flex-row gap-1 px-4"}>
              <If when={busy()}>
                <Image src={icon("icon_refresh")} class={"size-3 tint-primary-foreground" + (reduceMotion() ? "" : " animate-spin")} />
              </If>
              <Text class="text-sm font-medium text-primary-foreground">{t("aliasDialog.ok")}</Text>
            </Button>
          </View>
        </Frame>
      </If>
    </>
  )
}
