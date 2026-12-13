import { cleanup, Image, openUrl, reduceMotion, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Combobox, Dialog, Terminal, type TerminalRef } from "nsh/base"
import { button, panel } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { fail } from "../../../core/Notification"
import { t } from "../../../lang"
import { terminalFamily } from "../../../store/Editor"
import { Creation } from "./Controller"
import { frameworks } from "./Frameworks"
import { Gallery, GalleryState } from "./Gallery"

type Key = "php" | "composer" | "version"
type Site = { root: string; nginxRewrite: string }
const label = (name: string) => t("phpCreate." + name)
const row = button + " h-8 rounded px-[15px] border "
const frame = "mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg"
const layout = () => ({ width: 600, marginTop: windowSize().height * 0.15 })
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const

function Field(p: { state: Creation; name: Key }) {
  const open = signal(false)
  const key = p.name
  const id = "php-create-" + key
  const items = () => {
    if (key === "version")
      return frameworks[p.state.draft().framework]?.list.map(v => ({ value: v.version, title: v.name })) ?? []
    // The original new-project dialog lists all installations, unlike the
    // service project editor which excludes disabled entries.
    return [{ value: "system", title: label("system") }, ...p.state[key]().map(v => {
      const value = key === "composer" ? v.bin : v.phpBin ?? v.installDir.replace(/\/+$/, "") + "/bin/php"
      return { value, title: v.version + "-" + value }
    })]
  }
  const selected = () => p.state.draft()[key]
  const choose = (value?: string) => {
    if (value) p.state.change({ [key]: value === "system" ? "" : value })
  }
  return <View class="h-8 flex-row items-center justify-between">
    <Text class="text-sm text-foreground">{label(key)}</Text>
    <Combobox testID={id} inputTestID={id + "-input"} accessibilityLabel={label(key)}
      class="h-8 w-56 flex-row items-center gap-2 rounded border border-input bg-dialog px-3 hover:border-disabled focus-within:border-primary"
      inputClass="flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"
      items={items()} value={selected() ? [selected()] : []} placeholder={label("select")}
      onChange={({ value }) => choose(value[0])} onOpenChange={e => open.set(e.open)}
      triggerButton={<View class="size-3.5 items-center justify-center" accessibilityLabel={label(key)}>
        <View class={"size-2 rotate-45 border-disabled " + (open() ? "mt-1 border-t border-l" : "mb-1 border-b border-r")} />
      </View>}
      offset={12} margin={8} popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
      popupStyle={{ width: Math.min(windowSize().width - 32, items().reduce((n, item) =>
        Math.max(n, 43 + item.title.length * 7), 224)) }}
      listClass="max-h-[260px]" itemClass="h-[34px] justify-center px-5 focus:bg-accent"
      renderItem={item => <Text testID={id + "-option-" + encodeURIComponent(item.value)}
        style={clip} class={"text-sm " + ((selected() || "system") === item.value ?
          "font-semibold text-primary" : "text-foreground")}>{item.title}</Text>}
      empty={<Text class="p-3 text-sm text-muted-foreground">{t("empty")}</Text>} />
  </View>
}

function Form(p: { state: Creation }) {
  return <View class="mx-2.5 rounded-lg bg-form-panel p-5">
    <View class="h-[42px] mt-5 mb-6 flex-row gap-8 items-center">
      <View class="h-full min-w-0 flex-1 justify-center border-b-2 border-form-line">
        <Text testID="php-create-directory" style={clip} class={"text-sm " +
          (p.state.draft().dir ? "text-foreground" : "text-muted-foreground")}>
          {p.state.draft().dir || label("root")}
        </Text>
      </View>
      <Button testID="php-create-choose" class={button + " self-end size-[18px]"} accessibilityLabel={label("root")}
        disabled={p.state.choosing()} onPress={() => void p.state.choose()}>
        <Image src={icon("folder")} class="size-[18px] tint-success" />
      </Button>
    </View>
    <View class="gap-[15px] pt-[11px]">
      <Field state={p.state} name="php" />
      <Field state={p.state} name="composer" />
      <Field state={p.state} name="version" />
    </View>
  </View>
}

function Output(p: { state: Creation }) {
  let view: TerminalRef | undefined, release: (() => void) | undefined
  cleanup(() => release?.())
  return <View class="flex-1 min-h-0 mx-2.5 overflow-hidden">
    <Terminal testID="php-create-terminal" accessibilityLabel="Composer"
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

function Close(p: { dismiss(): void }) {
  return <Button testID="php-create-close" accessibilityLabel={t("close")}
    class={button + " -mr-1 -mt-2 size-7"} onPress={p.dismiss}>
    <Image src={icon("close")} class="size-3 tint-disabled" />
  </Button>
}

function CreateDialog(p: { state: Creation; handoff(site: Site): Promise<boolean> }) {
  const state = p.state
  const created = () => state.phase() === "created"
  const reconnect = () => state.phase() === "unknown"
  const running = () => state.busy() && !reconnect()
  const saving = signal(false)
  const dismiss = () => { if (!saving()) state.hide() }
  const accept = async () => {
    if (!created()) { state.submit(); return }
    if (saving()) return
    saving.set(true)
    try {
      if (await p.handoff(state.site())) state.cancel()
    } catch (error) { fail(error) }
    finally { saving.set(false) }
  }
  return <Dialog testID="php-create-dialog" accessibilityLabel={state.draft().framework}
    class={frame} backdropClass="bg-black/50" closeOnBackdropPress={false} closeOnEscape={!saving()}
    onOpenChange={({open}) => { if (!open) dismiss() }}
    style={{ ...layout(), width: running() ? Math.max(600, windowSize().width * 0.75) : 600,
      height: running() ? windowSize().height * 0.75 :
        state.phase() === "form" ? 393.5 : Math.min(windowSize().height * 0.85 - 8, 586.5) }}>
    <If when={!!state.error()}>
      <View class="absolute left-0 right-0 items-center" style={{ top: 16 - windowSize().height * 0.15 }}>
        <View class="max-w-full flex-row items-center gap-2 rounded bg-error-alert px-4 py-3">
          <View class="size-3.5 rounded-full bg-error-label items-center justify-center">
            <Image src={icon("close")} class="size-2 tint-white" />
          </View>
          <Text accessibilityLiveRegion="assertive" class="shrink text-sm text-error-label select-text"
            style={{ numberOfLines: 3 }}>{state.error()}</Text>
          <Button testID="php-create-dismiss-error" accessibilityLabel={t("close")} class={button + " size-4"}
            onPress={() => state.error.set("")}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
        </View>
      </View>
    </If>
    <View class="h-[45.5px] flex-row justify-between">
      <Text class="text-lg text-foreground">{state.draft().framework}</Text>
      <Close dismiss={dismiss} />
    </View>
    <If when={state.phase() === "form"} else={<Output state={state} />}>
      <Form state={state} />
    </If>
    <View class="mt-auto pt-[21px] flex-row items-center justify-end gap-3" style={{ marginBottom: running() ? 13.5 : 0 }}>
      <Button testID="php-create-cancel" class={row + "border-border bg-dialog"} onPress={state.cancel}
        disabled={saving() || state.canceling() || state.phase() === "closing"}>
        <Text class="text-sm text-foreground">{created() ? label("ok") : t("cancel")}</Text>
      </Button>
      <Button testID="php-create-confirm" class={row + "flex-row gap-1.5 border-primary bg-primary hover:bg-primary-hover"}
        disabled={!state.ready() || running() || saving()} busy={running() || saving()} onPress={() => void accept()}>
        <If when={running() || saving()}>
          <Image src={icon("icon_refresh")} class={"size-3.5 tint-primary-foreground" + (reduceMotion() ? "" : " animate-spin")} />
        </If>
        <Text class="text-sm text-primary-foreground">{label(created() ? "createHost" : reconnect() ? "reconnect" : "ok")}</Text>
      </Button>
    </View>
  </Dialog>
}

export function projectCreation(
  handoff: (site: Site) => Promise<boolean>, SiteEditor: () => JSX.Element,
  state = new Creation(), visit = (url: string) => { void openUrl(url).catch(fail) },
) {
  const gallery = new GalleryState()
  const picker = signal(false)
  const Cards = (p: { dialog?: boolean }) => <Gallery dialog={p.dialog} state={gallery} choose={state.open} visit={visit} />
  const Dialogs = () => <If when={state.visible()}>
    <CreateDialog state={state} handoff={async site => {
      if (!await handoff(site)) return false
      picker.set(false)
      return true
    }} />
  </If>
  const close = () => picker.set(false)
  return {
    tab: { id: "create", title: () => label("title"), page: () => <>
      <View class={panel + " p-8"}><Cards /></View>
      <Dialogs />
      <SiteEditor />
    </> },
    fromSite: () => picker.set(true),
    sitePicker: () => <>
      <If when={picker()}>
        <Dialog testID="site-new-project" accessibilityLabel={label("title")} closeOnBackdropPress={false}
          class={frame} backdropClass="bg-black/50" onOpenChange={({open}) => { if (!open) close() }}
          style={{ ...layout(), height: Math.min(582, windowSize().height * 0.85 - 8) }}>
          <View class="h-[45px] flex-row justify-between">
            <Text class="text-base text-foreground">{label("title")}</Text>
            <View class="h-6 justify-center rounded bg-primary px-3"><Text class="text-xs text-primary-foreground">PHP</Text></View>
            <Close dismiss={close} />
          </View>
          <View class="flex-1 min-h-0 mx-2.5 mb-[5px]"><Cards dialog /></View>
        </Dialog>
      </If>
      <Dialogs />
    </>,
    busy: state.busy,
    dispose: state.dispose,
  }
}
