import { cleanup, Overlay, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Toast } from "nsh/base"
import { windowMessages, message } from "../../core/Notification"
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
  return <If when={modals().at(-1) === host && windowMessages().length > 0}>
    <Overlay class="absolute top-4 inset-x-0 items-center gap-4" style={{ zIndex: 99999, pointerEvents: "box-none" }}
      onCancel={() => windowMessages().at(-1)?.dismiss()}>
      <Each of={windowMessages()} key={item => item.event}>
        {item => <Toast testID={item().event.bad ? "message-error" : "message-info"} accessibilityLabel={message(item().event)}
          class={"flex-row items-center gap-2 rounded border px-4 py-3 " +
            (item().event.bad ? "bg-error-alert border-error-label/20" : "bg-muted border-border")}
          style={{ maxWidth: windowSize().width * .7 }}
          onMouseEnter={() => item().pause()} onMouseLeave={() => item().resume()}>
          <View class={"size-3.5 rounded-full items-center justify-center " +
            (item().event.bad ? "bg-error-label" : "bg-muted-foreground")}>
            <Text class="text-xs text-white">{item().event.bad ? "×" : "i"}</Text>
          </View>
          <Scroll class="shrink min-w-0" style={{ maxHeight: windowSize().height * .7 - 26 }}>
            <Text class={"text-sm select-text " + (item().event.bad ? "text-error-label" : "text-muted-foreground")}
              style={{ lineHeight: 18 }}>{message(item().event)}</Text>
          </Scroll>
          <Button testID="message-close" accessibilityLabel={t("close")} onPress={() => item().dismiss()}
            class="size-3.5 items-center justify-center"><Text class="text-sm text-disabled">×</Text></Button>
        </Toast>}
      </Each>
    </Overlay>
  </If>
}
