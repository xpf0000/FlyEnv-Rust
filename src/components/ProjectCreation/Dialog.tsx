import { cleanup, Image, reduceMotion, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Combobox, Dialog, Terminal, type TerminalRef } from "nsh/base"
import { button } from "../UI"
import { icon } from "../UI/icons"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import type { CreationTask } from "./Task"

registerMessages("template", {
  title: ["New Project", "新建项目"],
  root: ["Document Root Directory", "Document Root Directory"],
  version: ["Framework Version", "框架版本"],
  select: ["Select", "Select"],
  system: ["Versions set using environment variables", "使用环境变量设定版本"],
  ok: ["OK", "确定"],
  reconnect: ["Reconnect", "重新连接"],
})

export const label = (name: string) => t("template." + name)
type Draft = { dir: string; framework: string; version: string }
type Model = Pick<CreationTask<Draft>,
  "module" | "error" | "phase" | "choosing" | "canceling" | "busy" | "ready" | "choose" | "hide" |
  "bind" | "write" | "resize" | "submit" | "cancel"> & { draft(): Draft }

export type Choice = {
  key: string
  title(): string
  items(): { value: string; title: string }[]
  value(): string
  select(value: string): void
}
type FormProps = { state: Model; fields: Choice[] }
const row = button + " h-8 rounded px-[15px] border "
export const frame = "mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg"
export const layout = () => ({ width: 600, marginTop: windowSize().height * 0.15 })
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const

function Field(p: { state: Model; field: Choice }) {
  const open = signal(false)
  const { key, items, value: selected, title, select } = p.field
  const id = p.state.module + "-create-" + key
  // Allow for the selected row's semibold font and full-width path characters.
  const width = () => Math.min(windowSize().width - 16, items().reduce((n, item) => {
    const columns = Array.from(item.title).reduce((sum, c) => sum + (c.charCodeAt(0) > 255 ? 2 : 1), 0)
    return Math.max(n, 44 + Math.ceil(columns * 7.4))
  }, 224))
  // The input starts 30 px to the right of the centred dialog's midpoint.
  const lateral = () => key === "runtime" && width() > windowSize().width / 2 - 50 &&
    width() <= windowSize().width / 2 + 10
  const choose = (value?: string) => {
    if (value) select(value === "system" ? "" : value)
  }
  return <View class="h-8 flex-row items-center justify-between">
    <Text class="text-sm text-foreground">{title()}</Text>
    <Combobox testID={id} inputTestID={id + "-input"} accessibilityLabel={title()}
      class="h-8 w-56 flex-row items-center gap-2 rounded border border-input bg-dialog px-3 hover:border-disabled focus-within:border-primary"
      inputClass="flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"
      items={items()} value={selected() ? [selected()] : []} placeholder={label("select")}
      onChange={({ value }) => choose(value[0])} onOpenChange={e => open.set(e.open)}
      triggerButton={<View class="size-3.5 items-center justify-center" accessibilityLabel={title()}>
        <View class={"size-2 rotate-45 border-disabled " + (open() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
      </View>}
      offset={12} margin={8} popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
      placement={lateral() ? "left" : "bottom"} align={lateral() ? "center" : "start"}
      popupStyle={{ width: width() }}
      listClass="max-h-[260px]" itemClass="h-[34px] justify-center px-5 focus:bg-accent"
      renderItem={item => <Text testID={id + "-option-" + encodeURIComponent(item.value)}
        style={clip} class={"text-sm " + ((selected() || "system") === item.value ?
          "font-semibold text-primary" : "text-foreground")}>{item.title}</Text>}
      empty={<Text class="p-3 text-sm text-muted-foreground">{t("empty")}</Text>} />
  </View>
}

function Form(p: FormProps) {
  return <View class="mx-2.5 rounded-lg bg-form-panel p-5">
    <View class="h-[42px] mt-5 mb-6 flex-row gap-8 items-center">
      <View class="h-full min-w-0 flex-1 justify-center border-b-2 border-form-line">
        <Text testID={p.state.module + "-create-directory"} style={clip} class={"text-sm " +
          (p.state.draft().dir ? "text-foreground" : "text-muted-foreground")}>
          {p.state.draft().dir || label("root")}
        </Text>
      </View>
      <Button testID={p.state.module + "-create-choose"} class={button + " self-end size-[18px]"} accessibilityLabel={label("root")}
        disabled={p.state.choosing()} onPress={() => void p.state.choose()}>
        <Image src={icon("folder")} class="size-[18px] tint-success" />
      </Button>
    </View>
    <View class="gap-[15px] pt-[11px]">
      <Each of={p.fields} key={item => item.key}>{field => <Field state={p.state} field={field()} />}</Each>
    </View>
  </View>
}

function Output(p: { state: Model; terminal: string }) {
  let view: TerminalRef | undefined, release: (() => void) | undefined
  cleanup(() => release?.())
  return <View class="flex-1 min-h-0 mx-2.5 overflow-hidden">
    <Terminal testID={p.state.module + "-create-terminal"} accessibilityLabel={p.terminal}
      class="flex-1 min-h-0 p-0 bg-card" cursorClass="bg-foreground/60"
      fontFamily={terminalFamily()} fontSize={14} lineHeight={19} scrollback={3000}
      ref={r => {
        if (view === r) return
        release?.()
        view = r
        release = p.state.bind(r)
      }}
      onData={({data}) => p.state.write(data)} onResize={({cols,rows}) => p.state.resize(cols,rows)} />
  </View>
}

export function Close(p: { id: string; dismiss(): void }) {
  return <Button testID={p.id} accessibilityLabel={t("close")}
    class={button + " -mr-1 -mt-2 size-7"} onPress={p.dismiss}>
    <Image src={icon("close")} class="size-3 tint-disabled" />
  </Button>
}

export function CreateDialog(p: FormProps & {
  terminal: string
  authorize?(): boolean | Promise<boolean>
  finish(): Promise<boolean>
  nextAction?: () => string
}) {
  const state = p.state
  const created = () => state.phase() === "created"
  const reconnect = () => state.phase() === "unknown"
  const running = () => state.busy() && !reconnect()
  const expanded = () => running() || (created() && !p.nextAction)
  const saving = signal(false)
  const dismiss = () => { if (!saving()) state.hide() }
  const accept = async () => {
    if (saving() || !state.ready()) return
    saving.set(true)
    try {
      if (created()) {
        if (await p.finish()) state.cancel()
      } else if (reconnect() || !p.authorize || await p.authorize()) {
        state.submit()
      }
    } catch (error) { fail(error) }
    finally { saving.set(false) }
  }
  return <Dialog testID={p.state.module + "-create-dialog"} accessibilityLabel={state.draft().framework}
    class={frame} backdropClass="bg-black/50" closeOnBackdropPress={false} closeOnEscape={!saving()}
    onOpenChange={({open}) => { if (!open) dismiss() }}
    style={{ ...layout(), width: expanded() ? Math.max(600, windowSize().width * 0.75) : 600,
      height: expanded() ? windowSize().height * 0.75 :
        state.phase() === "form" ? 252.5 + p.fields.length * 47 : Math.min(windowSize().height * 0.85 - 8, 586.5) }}>
    <If when={!!state.error()}>
      <View class="absolute left-0 right-0 items-center" style={{ top: 16 - windowSize().height * 0.15 }}>
        <View class="max-w-full flex-row items-center gap-2 rounded bg-error-alert px-4 py-3">
          <View class="size-3.5 rounded-full bg-error-label items-center justify-center">
            <Image src={icon("close")} class="size-2 tint-white" />
          </View>
          <Text accessibilityLiveRegion="assertive" class="shrink text-sm text-error-label select-text"
            style={{ numberOfLines: 3 }}>{state.error()}</Text>
          <Button testID={p.state.module + "-create-dismiss-error"} accessibilityLabel={t("close")} class={button + " size-4"}
            onPress={() => state.error.set("")}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
        </View>
      </View>
    </If>
    <View class="h-[45.5px] flex-row justify-between">
      <Text class="text-lg text-foreground">{state.draft().framework}</Text>
      <Close id={state.module + "-create-close"} dismiss={dismiss} />
    </View>
    <If when={state.phase() === "form"} else={<Output state={state} terminal={p.terminal} />}>
      <Form state={state} fields={p.fields} />
    </If>
    <View class="mt-auto pt-[21px] flex-row items-center justify-end gap-3" style={{ marginBottom: expanded() ? 13.5 : 0 }}>
      <If when={!created() || !!p.nextAction}>
      <Button testID={p.state.module + "-create-cancel"} class={row + "border-border bg-dialog"} onPress={state.cancel}
        disabled={saving() || state.canceling() || state.phase() === "closing"}>
        <Text class="text-sm text-foreground">{created() ? label("ok") : t("cancel")}</Text>
      </Button>
      </If>
      <Button testID={p.state.module + "-create-confirm"} class={row + "flex-row gap-1.5 border-primary bg-primary hover:bg-primary-hover"}
        disabled={!state.ready() || running() || saving()} busy={running() || saving()} onPress={() => void accept()}>
        <If when={running() || saving()}>
          <Image src={icon("icon_refresh")} class={"size-3.5 tint-primary-foreground" + (reduceMotion() ? "" : " animate-spin")} />
        </If>
        <Text class="text-sm text-primary-foreground">{created() && p.nextAction ? p.nextAction() : label(reconnect() ? "reconnect" : "ok")}</Text>
      </Button>
    </View>
  </Dialog>
}
