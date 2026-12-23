import { Scroll, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { t } from "../../lang/index"
import { message, notices } from "../../core/Notification"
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
