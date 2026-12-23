import { Scroll, Text, View, windowSize } from "nsh"
import { Button, Dialog, Toast } from "nsh/base"
import { t } from "../../lang/index"
import { message, notice, notices } from "../../core/Notification"
import { ToastMotion, toastRows } from "../../components/UI/ToastMotion"
import { Empty, faint, font, Header, IconButton } from "../../components/UI/index"

export function Activity(p: { open: boolean; close: () => void }) {
  return (
    <Dialog
      open={p.open}
      onOpenChange={() => p.close()}
      animation="fade"
      accessibilityLabel={t("lastAction")}
      class="rounded-lg border border-border bg-card p-4"
      backdropClass="bg-overlay"
    >
      <View
        style={{
          width: Math.min(640, windowSize().width - 64),
          height: Math.min(420, windowSize().height - 90),
        }}
        class="gap-3"
      >
        <Header
          label={t("lastAction")}
          right={<IconButton name="close" label={t("close")} onPress={() => p.close()} />}
        />
        <Scroll class="flex-1">
          <Each of={notices()}>
            {(n) => (
              <View class="gap-1 border-b border-border py-2">
                <Text class={faint}>{n().time}</Text>
                <Text class={"select-text " + (n().bad ? "text-sm text-destructive" : font)}>
                  {message(n())}
                </Text>
              </View>
            )}
          </Each>
          <If when={!notices().length}>
            <Empty label={t("empty")} />
          </If>
        </Scroll>
      </View>
    </Dialog>
  )
}
export function Notification(p: { folded: boolean }) {
  const success = () => {
    const n = notice()
    return n?.key === "success" && !n.bad && !n.detail ? n : null
  }
  const { rows, remove } = toastRows(() => {
    const n = success()
    return n ? [n] : []
  }, true)
  return <>
    <If when={success() ? null : notice()}>
      {(n) => (
        <Toast
          accessibilityLabel={message(n())}
          class="absolute bottom-24 right-6 flex-row items-center gap-2 rounded-lg border border-border bg-popover px-3 py-2 shadow-md"
          style={{ width: Math.min(540, windowSize().width - (p.folded ? 45 : 280) - 48) }}
        >
          <Text
            class={
              "select-text " +
              (n().bad ? "text-destructive" : "text-popover-foreground") +
              " text-sm flex-1 min-w-0"
            }
            style={{ numberOfLines: 4 }}
          >
            {message(n())}
          </Text>
          <IconButton
            id="notice-close"
            name="close"
            label={t("close")}
            onPress={() => notice.set(null)}
          />
        </Toast>
      )}
    </If>
    <Each of={rows()} key={n => n}>
      {n => (
        <View class="absolute top-4 right-0 items-center" style={{ left: p.folded ? -45 : -280, pointerEvents: "box-none" }}>
          <ToastMotion leaving={success() !== n()} remove={() => remove(n())}>
            <Toast accessibilityLabel={message(n())}
              class="h-[42px] flex-row items-center gap-2 px-4 rounded bg-success-alert">
              <View class="size-3.5 rounded-full bg-success-label justify-center items-center">
                <Text class="text-xs text-white">✓</Text>
              </View>
              <Text class="text-base text-success-label">{message(n())}</Text>
              <Button testID="notice-close" accessibilityLabel={t("close")} onPress={() => { if (notice() === n()) notice.set(null) }}
                class="size-3.5 items-center justify-center"><Text class="text-sm text-disabled">×</Text></Button>
            </Toast>
          </ToastMotion>
        </View>
      )}
    </Each>
  </>
}
