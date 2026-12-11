import { Text, View, windowSize } from "nsh"
import { Sheet } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { request, type LogChunk } from "../../bridge"
import { LogView } from "../../components/Log"
import { font, IconButton } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang/index"

export function AppLogDrawer(p: { close(): void }) {
  return (
    <Sheet
      open
      side="right"
      onOpenChange={({ open }) => { if (!open) p.close() }}
      accessibilityLabel={t("appLog")}
      popupStyle={{ width: Math.round(windowSize().width * 0.75) }}
      popupClass="bg-card"
      backdropClass="bg-overlay"
    >
      <View class="min-h-0 flex-1">
        <View class="flex-row items-center gap-3 border-b border-border bg-background dark:bg-sidebar p-3">
          <IconButton id="app-log-close" name="close" label={t("close")} onPress={p.close} />
          <Text class={font}>{t("appLog")}</Text>
        </View>
        <LogView
          editorId="app-log-editor"
          presentation="application"
          label={t("appLog")}
          read={(cursor) => request<LogChunk>("application.log", { cursor })}
          clear={(cursor) => request<LogChunk>("application.clearLog", { id: cursor?.id })}
          reveal={() => FlyEnv.revealApplicationLog()}
          fail={fail}
        />
      </View>
    </Sheet>
  )
}
