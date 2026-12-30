import { cleanup, Clipboard, computed, effect, Image, keymap, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX, type Signal, type ViewRef } from "nsh"
import { Button, Dialog, Terminal, Tooltip, type TerminalRef } from "nsh/base"
import { button } from "../UI"
import Warning from "../../../assets/icons/element-plus/WarningFilled.svg"
import { icon } from "../UI/icons"
import { MessageLayer } from "../UI/MessageLayer"
import { terminalFamily } from "../../store/Editor"
import { t } from "../../lang"
import { helper, installerSelection, type HelperController, type InstallerDisplay } from "./Controller"
import { label } from "./lang"

export function HelperButton(p: { id: string; text: string; press(): void; disabled?: boolean; loading?: boolean; primary?: boolean; tip?: string }) {
  let anchor: ViewRef | undefined
  // Element Plus paints a 30% loading mask over the disabled primary colors.
  const masked = () => p.primary && p.loading
  return <Button ref={view => { anchor = view }} testID={p.id} accessibilityLabel={p.text} disabled={p.disabled || p.loading} busy={p.loading}
    onPress={p.press} tooltip={p.tip ? <HelperTip text={p.tip} anchor={() => anchor} /> : undefined}
    class={"group h-8 flex-row items-center justify-center gap-1.5 rounded border px-[15px] focus-visible:ring-2 focus-visible:ring-ring active:opacity-70 " +
      (masked() ? "bg-helper-loading border-helper-loading"
        : p.primary ? "bg-primary border-primary hover:bg-primary-hover"
        : p.disabled ? "bg-onboarding-card border-form-border"
        : "bg-onboarding-card border-form-border hover:bg-helper-button-hover hover:border-helper-button-edge disabled:opacity-50")}>
    <If when={p.loading}>
      <Image src={icon("Loading")} class={"size-3.5 " + (p.primary ? "tint-helper-loading-text" : "tint-foreground") +
        (reduceMotion() ? "" : " animate-spin")} />
    </If>
    <Text style={{ letterSpacing: /[\u3400-\u9fff]/.test(p.text) ? 0.24 : 0 }}
      class={"text-sm font-medium " + (masked() ? "text-helper-loading-text"
        : p.primary ? "text-primary-foreground" : p.disabled ? "text-disabled" : "text-dialog-foreground group-hover:text-primary")}>{p.text}</Text>
  </Button>
}

export function HelperTip(p: {
  text: string
  linux?: boolean
  popover?: boolean
  hint?: "top" | "bottom"
  maxWidth?: number
  anchor(): ViewRef | undefined
}) {
  const wrapped = signal(false)
  const chinese = () => /[\u3400-\u9fff]/.test(p.text)
  const arrow = signal<{ left: number; below: boolean } | undefined>(undefined)
  let body: ViewRef | undefined
  const position = async () => {
    const [icon, box] = await Promise.all([p.anchor()?.measure(), body?.measure()])
    if (!icon || !box) return
    const center = icon.pagePosition.x + icon.bounds.size.width / 2 - box.pagePosition.x
    arrow.set({ left: Math.max(0, Math.min(box.bounds.size.width - 10, center - 5)),
      below: box.pagePosition.y > icon.pagePosition.y })
  }
  return <Tooltip testID="helper-tooltip" placement={p.hint ?? "top"} offset={12} margin={0}
    delay={p.hint ? 600 : p.linux ? 0 : p.popover ? 300 : 200} onOpen={() => void position()}
    class={p.popover
      ? "rounded bg-helper-popover border border-helper-popover-border p-3 shadow-md"
      : "rounded bg-helper-heading px-3 py-1.5"}>
    <View ref={view => { body = view }} class="relative" onLayout={({bounds}) => {
      if (p.popover) wrapped.set(bounds.size.height > 23)
      void position()
    }}>
      <Text class={"text-base " + (chinese() ? "font-light " : "font-normal ") +
          (p.popover ? "text-dialog-foreground" : "text-dialog")}
        style={{ width: p.hint ? undefined : p.popover ? (wrapped() ? p.maxWidth : undefined) : p.linux ? 480 : 320,
          maxWidth: p.popover ? p.maxWidth : undefined,
          letterSpacing: chinese() ? (p.popover || p.hint ? 0.4 : 0.24) : 0,
          lineHeight: p.popover ? 22.4 : p.linux || p.hint ? 20 : 26 }}>{p.text}</Text>
      <If when={!!arrow()}>
        <View class={"pointer-events-none absolute size-2.5 rotate-45 rounded-[1px] " +
          (p.popover ? "bg-helper-popover border-helper-popover-border " +
            (arrow()?.below ? "-top-[18px] border-l border-t" : "-bottom-[18px] border-b border-r")
            : "bg-helper-heading " + (arrow()?.below ? "-top-[11px]" : "-bottom-[11px]"))}
          style={{ left: arrow()?.left }} />
      </If>
    </View>
  </Tooltip>
}

export function HelperClose(p: { id: string; close(): void }) {
  return <Button testID={p.id} accessibilityLabel={t("close")} onPress={p.close}
    class={button + " group absolute -top-4 -right-4 size-12"}>
    <Image src={icon("close")} class="size-3 tint-disabled group-hover:tint-primary" />
  </Button>
}

export function HelperTitle(p: { heading: string; children?: JSX.Element; tipId?: string; tip?: string; linux?: boolean; popover?: boolean }) {
  let anchor: ViewRef | undefined
  const center = signal(0)
  // Element Plus caps the centered popover at the viewport. Its text
  // also needs to leave room for 12 pt padding and a border on each side.
  const maxWidth = () => Math.max(160, Math.min(windowSize().width, 2 * (windowSize().width - center())) - 26)
  return <View class="flex-row items-center gap-1 px-2.5" style={{ minHeight: 70.25, paddingVertical: 21.5 }}>
    <Text class="shrink min-w-0 text-[15px] font-medium text-foreground dark:text-form-line" style={{
      lineHeight: 26.25, letterSpacing: p.popover || p.tip ? (/[\u3400-\u9fff]/.test(p.heading) ? 0.4 : 0.16) : undefined,
    }}>{p.heading}</Text>
    {p.children}
    <If when={!!p.tip}>
      <View ref={view => { anchor = view }} focusable accessibilityLabel={p.tip} testID={p.tipId ?? (p.popover ? "auto-start-help" : "helper-title-help")}
        onMouseEnter={event => center.set(event.pagePosition.x - event.position.x + 6)}
        tooltip={<HelperTip text={p.tip!} linux={p.linux} popover={p.popover} maxWidth={maxWidth()} anchor={() => anchor} />}>
        <Image src={icon("Question")} class="size-3 tint-foreground dark:tint-form-line" />
      </View>
    </If>
  </View>
}

export function HelperSettings(p: { controller?: HelperController }) {
  const owner = p.controller ?? helper
  return <View testID="helper-settings" class="flex-row items-start gap-[30px]">
    <View class="flex-1 min-w-0">
      <HelperTitle heading={label("flyenvHelper")} linux tip={owner.os === "linux" ? label("linuxHelperScope") : undefined} />
      <View testID="helper-fix-panel" class="rounded-lg bg-helper-panel flex-row items-center py-[30px] px-5">
        <HelperButton id="helper-fix" text={label("flyenvHelperBtn")} loading={owner.loading()} press={() => void owner.fix()} />
      </View>
    </View>
    <View class="flex-1 min-w-0" />
  </View>
}

const terminalBodyHeight = () => Math.max(0, windowSize().height * .75 - 130.5)
const cellHeight = 19

function InstallerTerminal(p: { owner: HelperController; selection: Signal<string> }) {
  const owner = p.owner
  let terminal: InstallerDisplay | undefined
  let grid: { cols: number; rows: number } | undefined
  const selection = p.selection
  let blink: ReturnType<typeof setInterval> | undefined
  const cursor = signal(true)
  cleanup(() => {
    if (blink !== undefined) clearInterval(blink)
    owner.detach(terminal)
    selection.set("")
  })
  // GTK copies a focused area's visual rows before the terminal sees
  // Ctrl+C. Only override that shortcut while this selection spans rows.
  const multipleRows = computed(() => selection().includes("\n"))
  effect(() => {
    if (!multipleRows()) return
    const copy = () => {
      if (terminal && selection()) owner.write("\x03", terminal)
    }
    const options = { when: "always", overFocused: true, scope: "window" } as const
    cleanup(keymap.bind({ "ctrl+c": copy, "ctrl+shift+c": copy }, options))
    if (owner.os === "macos") cleanup(keymap.bind("cmd+c", copy, options))
  })
  function resized(size: { cols: number; rows: number }) {
    const first = !grid
    grid = size
    if (!terminal) return
    if (first) owner.attach(terminal, size)
    else owner.resize(size.cols, size.rows, terminal)
  }
  function attach(view: TerminalRef) {
    terminal = {
      reset() { selection.set(""); view.reset() },
      write(data) { view.write(data) },
      copySelection(output) {
        const selected = selection()
        if (!selected) return false
        void Clipboard.writeText(installerSelection(selected, output, grid?.cols))
        return true
      },
      focus() {
        view.focus()
        cursor.set(true)
        if (blink !== undefined) clearInterval(blink)
        if (!reduceMotion()) blink = setInterval(() => cursor.update(value => !value), 600)
      },
    }
    if (grid) owner.attach(terminal, grid)
  }
  // XTerm leaves partial rows below its screen. NSH aligns its list to
  // the bottom, so give it only the complete rows and reserve the gutter.
  return <View testID="helper-pty" selectable={owner.os !== "linux"}
    onSelectionChange={event => selection.set(event.text)}
    class="flex-1 min-h-0 w-full text-helper-terminal-ink selection:bg-helper-terminal-selection"
    style={{paddingBottom: terminalBodyHeight() % cellHeight}}>
    <Terminal accessibilityLabel={t("terminal")} class="flex-1 min-h-0 w-full bg-card text-helper-terminal-ink pr-[15px]"
      fontFamily={terminalFamily('Menlo, Monaco, "Courier New", monospace')}
      fontSize={14} lineHeight={cellHeight} scrollback={1000}
      cursorClass="bg-helper-terminal-cursor w-2" cursorStyle={{opacity:cursor() ? 1 : 0}}
      ref={attach} onData={({ data }) => owner.write(data, terminal)} onResize={resized} />
  </View>
}

function Installation(p: { owner: HelperController }) {
  const owner = p.owner
  cleanup(owner.mountInstallation())
  const close = () => void owner.close()
  const selection = signal("")
  const terminalView = () => <If when={owner.terminalVisible()}><InstallerTerminal owner={owner} selection={selection} /></If>
  return <Dialog open testID="helper-install" accessibilityLabel={label("helperInstallTitle")}
    animation={reduceMotion() ? "none" : "fade"} closeOnBackdropPress={false} closeOnEscape={!owner.loading()}
    onOpenChange={event => { if (!event.open) close() }}
    backdropClass="bg-black/50" class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg"
    style={{ width: Math.max(600, windowSize().width * .75), height: windowSize().height * .75,
      marginTop: windowSize().height * .15 }}>
    <View class="h-[40.5px] shrink-0">
      <Text class="text-lg font-normal text-helper-heading" style={{ lineHeight: 25 }}>{label("helperInstallTitle")}</Text>
      <If when={!owner.loading()}>
        <HelperClose id="helper-close" close={close} />
      </If>
    </View>
    <If when={owner.os === "linux"} else={<View class="flex-1 min-h-0 px-2.5 py-[5px]">{terminalView()}</View>}>
      <Scroll testID="helper-install-body" class="flex-1 min-h-0">
        {/* GTK reveals the focused selection area during a drag. Use the
            full scrolling content as its bounds so the terminal stays put.
            Only terminal text belongs to this selection. */}
        <View selectable={owner.terminalVisible()} onSelectionChange={event => selection.set(event.text)}
          class="pl-2.5 pr-[25px] py-[5px] selection:bg-helper-terminal-selection">
          <Text class="select-none mb-3 text-sm font-normal text-dialog-foreground" style={{ lineHeight: 21 }}>{label("linuxHelperScope")}</Text>
          <View style={{height: terminalBodyHeight()}}>{terminalView()}</View>
        </View>
      </Scroll>
    </If>
    <View class="flex-row justify-end pt-4 shrink-0">
      <HelperButton id="helper-confirm" primary text={label("confirm")} loading={owner.loading()} press={close} />
    </View>
    <MessageLayer modal />
  </Dialog>
}

function Question(p: { owner: HelperController }) {
  const cancel = () => p.owner.decide(false)
  cleanup(cancel)
  return <Dialog open role="alertdialog" testID="helper-question" backdropTestID="helper-question-backdrop"
    animation={reduceMotion() ? "none" : "fade"} accessibilityLabel={label("warning")}
    accessibilityDescription={label("needInstallHelperTips")}
    onOpenChange={event => { if (!event.open) cancel() }}
    class="m-auto rounded bg-dialog p-3 shadow-lg" backdropClass="bg-black/50"
    style={{ width: Math.min(420, windowSize().width - 32) }}>
    <View class="h-9">
      <Text testID="helper-question-title" class="text-lg font-normal text-helper-heading" style={{ lineHeight: 24 }}>{label("warning")}</Text>
      <Button testID="helper-question-close" accessibilityLabel={t("close")} onPress={cancel}
        class={button + " group absolute -top-3 -right-3 size-10"}>
        <Image src={icon("close")} class="size-3 tint-disabled group-hover:tint-primary" />
      </Button>
    </View>
    <View class="flex-row items-center gap-3">
      <Image class="size-6 shrink-0 tint-helper-warning" src={Warning} />
      <Text testID="helper-question-message" class="flex-1 text-sm font-normal text-dialog-foreground" style={{ lineHeight: 24 }}>
        {label("needInstallHelperTips").replace(/\n/g," ")}
      </Text>
    </View>
    <View class="flex-row gap-3 justify-end pt-3">
      <HelperButton id="helper-question-cancel" text={label("cancel")} press={cancel} />
      <HelperButton id="helper-question-approve" primary text={label("confirm")} press={() => p.owner.decide(true)} />
    </View>
    <MessageLayer modal />
  </Dialog>
}

export function HelperDialog(p: { controller?: HelperController }) {
  const owner = p.controller ?? helper
  return <>
    <If when={owner.asking()}><Question owner={owner} /></If>
    <If when={owner.visible()}><Installation owner={owner} /></If>
  </>
}
