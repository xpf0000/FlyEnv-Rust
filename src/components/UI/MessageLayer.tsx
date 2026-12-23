import { cleanup, Image, Overlay, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Toast } from "nsh/base"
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

export function MessageLayer(p: { modal?: boolean }) {
  const host = p.modal ? Symbol() : undefined
  if (host) {
    modals.update(stack => [...stack, host])
    cleanup(() => modals.update(stack => stack.filter(id => id !== host)))
  }
  return <If when={modals().at(-1) === host}><ActiveMessages /></If>
}

// A new notice replaces the previous one. Concurrent tasks retain their own
// timers and dismiss callbacks, but all toasts share the same layout.
function ActiveMessages() {
  const current = toastRows(() => {
    const event = notice()
    return event ? [event] : []
  }, true)
  const tasks = toastRows(windowMessages)
  const cancel = () => {
    const last = windowMessages().at(-1)
    if (last) last.dismiss()
    else notice.set(null)
  }
  return <If when={tasks.rows().length || current.rows().length}>
    <Overlay class="absolute top-4 inset-x-0 items-center gap-4" style={{ zIndex: 99999, pointerEvents: "box-none" }}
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

function MessageToast(p: {
  event: Notice
  kind: "message" | "notice"
  dismiss(): void
  pause?(): void
  resume?(): void
}) {
  const bad = p.event.bad
  const info = !bad && (p.event.pending || p.event.key === "busy")
  const tone = bad ? "error" : info ? "info" : "success"
  // Plain saves and exports use the original success label. Keep the activity
  // record and any explicitly supplied details intact.
  const label = () => !bad && p.event.key === "saved" && !p.event.detail ? t("success") : message(p.event)
  return <Toast testID={p.kind + "-" + tone} accessibilityLabel={label()}
    class={"flex-row items-center gap-2 rounded px-4 " + (bad ? "border py-3 bg-error-alert border-error-label/20"
      : info ? "border py-3 bg-muted border-border" : "min-h-[42px] py-2.5 bg-success-alert")}
    style={{ maxWidth: windowSize().width * .7 }} onMouseEnter={p.pause} onMouseLeave={p.resume}>
    <Image testID={p.kind + "-icon"} src={bad ? ErrorIcon : info ? InfoIcon : SuccessIcon}
      class={"size-4 shrink-0 " + (bad ? "tint-error-label" : info ? "tint-muted-foreground" : "tint-success-label")} />
    <Scroll class="shrink min-w-0" style={{ maxHeight: windowSize().height * .7 - 26 }}>
      <Text class={"select-text " + (bad ? "text-sm text-error-label" : info
        ? "text-sm text-muted-foreground" : "text-base text-success-label")}
        style={{ lineHeight: bad || info ? 18 : 22 }}>{label()}</Text>
    </Scroll>
    <Button testID={p.kind + "-close"} accessibilityLabel={t("close")} onPress={p.dismiss}
      class="size-4 shrink-0 items-center justify-center">
      <Image src={CloseIcon} class="size-4 tint-disabled" />
    </Button>
  </Toast>
}
