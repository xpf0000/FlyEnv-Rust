import { cleanup, Image, Overlay, platform, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Toast } from "nsh/base"
import WarningIcon from "../../../assets/icons/element-plus/WarningFilled.svg"
import ErrorIcon from "../../../assets/icons/element-plus/CircleCloseFilled.svg"
import SuccessIcon from "../../../assets/icons/element-plus/SuccessFilled.svg"
import InfoIcon from "../../../assets/icons/element-plus/InfoFilled.svg"
import CloseIcon from "../../../assets/icons/element-plus/Close.svg"
import { windowMessages, message, notice, type Notice } from "../../core/Notification"
import { ToastMotion, toastRows } from "./ToastMotion"
import { t } from "../../lang"

// Native sheets own their input layer. Only the innermost mounted host
// renders the window's messages, so closing a toast never hits the backdrop.
const modals = signal<symbol[]>([])

export function MessageLayer(p: { modal?: boolean; topInset?: number }) {
  const host = p.modal ? Symbol() : undefined
  if (host) {
    modals.update(stack => [...stack, host])
    cleanup(() => modals.update(stack => stack.filter(id => id !== host)))
  }
  return <If when={modals().at(-1) === host}><ActiveMessages topInset={p.topInset} /></If>
}

// A new notice replaces the previous one. Concurrent tasks retain their own
// timers and dismiss callbacks, but all toasts share the same layout.
function ActiveMessages(p: {topInset?: number}) {
  const current = toastRows(() => {
    const event = notice()
    return event ? [event] : []
  }, true)
  const tasks = toastRows(windowMessages)
  const cancel = () => {
    const last = windowMessages().at(-1)
    if (last) last.dismiss()
    else {
      const current = notice()
      notice.set(null)
      current?.onEscape?.()
    }
  }
  return <If when={tasks.rows().length || current.rows().length}>
    <Overlay class="absolute top-4 inset-x-0 items-center gap-4" style={{ marginTop: p.topInset ?? 0, zIndex: 99999, pointerEvents: "box-none" }}
      onCancel={cancel}>
      <Each of={tasks.rows()} key={item => item.event}>
        {item => <ToastMotion leaving={!windowMessages().includes(item())} remove={() => tasks.remove(item())}>
          <MessageToast event={item().event} kind="message" dismiss={item().dismiss}
            pause={item().pause} resume={() => { if (windowMessages().includes(item())) item().resume() }} />
        </ToastMotion>}
      </Each>
      <Each of={current.rows()} key={event => event}>
        {event => <ToastMotion leaving={notice() !== event()} remove={() => current.remove(event())}>
          <MessageToast event={event()} kind="notice" dismiss={() => { if (notice() === event()) notice.set(null) }} />
        </ToastMotion>}
      </Each>
    </Overlay>
  </If>
}

// The renderer uses Element Plus for window messages. Keep the separate
// activity notices on their established theme, size and lifetime.
const messageColors = {
  warning: ["bg-message-warning-bg border-message-warning-edge", "tint-message-warning", "text-message-warning"],
  error: ["bg-error-alert border-message-error-edge", "tint-error-label", "text-error-label"],
  info: ["bg-message-info-bg border-message-info-edge", "tint-message-info", "text-message-info"],
  success: ["bg-success-alert border-message-success-edge", "tint-success", "text-success"],
}
const messageScrollbar = {
  mode: "always" as const,
  vertical: { class: "absolute inset-y-0 right-0 w-[15px] bg-message-track p-[3px]", thumbClass: "bg-message-thumb rounded-full" },
}

// AppKit tightens CJK punctuation at the right edge. Match Chromium's
// full punctuation advance and CJK tracking while keeping a selectable run.
function messageSpacing(text: string) {
  const line = text.split("\n", 1)[0]
  const characters = line.match(/[\u3000-\u303f\u3400-\u9fff\uff01-\uff60]/g)
  if (!characters) return undefined
  return .32 * characters.length / line.length
}

function MessageToast(p: {
  event: Notice
  kind: "message" | "notice"
  dismiss(): void
  pause?(): void
  resume?(): void
}) {
  const bad = p.event.bad
  const info = !bad && (p.event.pending || p.event.key === "busy")
  const warning = p.event.warning
  const tone = warning ? "warning" : bad ? "error" : info ? "info" : "success"
  // Plain saves and exports use the original success label. Keep the activity
  // record and any explicitly supplied details intact.
  const label = () => !bad && p.event.key === "saved" && !p.event.detail ? t("success") : message(p.event)
  const standard = p.kind === "message"
  const plain = standard && !!p.event.plain
  const [panel, tint, color] = messageColors[tone]
  const noticeClass = bad ? "border py-3 bg-error-alert border-error-label/20"
    : info ? "border py-3 bg-muted border-border" : "min-h-[42px] py-2.5 bg-success-alert"
  const noticeTint = bad ? "tint-error-label" : info ? "tint-muted-foreground" : "tint-success-label"
  const noticeFont = bad ? "text-sm text-error-label" : info ? "text-sm text-muted-foreground" : "text-base text-success-label"
  const maxHeight = () => windowSize().height * .7 - (standard ? 30 : 26)
  const bodyHeight = signal(0)
  return <Toast testID={p.kind + "-" + tone} accessibilityLabel={label()}
    class={"flex-row items-center gap-2 rounded " + (standard ? "border px-[15px] py-[11px] " + panel : "px-4 " + noticeClass)}
    style={{ maxWidth: plain ? windowSize().width - 32 : windowSize().width * .7 }}
    onMouseEnter={p.pause} onMouseLeave={p.resume}>
    <Image testID={p.kind + "-icon"} src={warning ? WarningIcon : bad ? ErrorIcon : info ? InfoIcon : SuccessIcon}
      class={"size-4 shrink-0 " + (standard ? tint : noticeTint)} />
    <Scroll testID={p.kind + "-content"} class="shrink min-w-0" style={{ maxHeight: plain ? undefined : maxHeight() }}
      scrollbar={standard ? messageScrollbar : undefined}>
      <Text testID={p.kind + "-text"} class={"select-text " + (standard ? "text-sm " + color : noticeFont)}
        onLayout={standard && !plain ? ({ bounds }) => bodyHeight.set(bounds.size.height) : undefined}
        style={{ lineHeight: plain ? 14 : standard || bad || info ? 18 : 22,
          letterSpacing: standard && platform.os === "macos" ? messageSpacing(label()) : undefined,
          paddingRight: standard && bodyHeight() > maxHeight() ? 15 : undefined }}>{label()}</Text>
    </Scroll>
    <If when={!p.event.plain}>
      <Button testID={p.kind + "-close"} accessibilityLabel={t("close")} onPress={p.dismiss}
        class="size-4 shrink-0 items-center justify-center">
        <Image src={CloseIcon} class={standard ? "size-4 tint-message-close" : "size-4 tint-disabled"} />
      </Button>
    </If>
  </Toast>
}
