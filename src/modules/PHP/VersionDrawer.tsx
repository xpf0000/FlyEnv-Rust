import { Text, View, windowSize, type JSX } from "nsh"
import { MessageLayer } from "../../components/UI/MessageLayer"
import { Button, Sheet } from "nsh/base"
import { Glyph } from "../../components/UI"
import { t } from "../../lang"

export type VersionPanel = { title: string; dismissOutside?: boolean; page(): JSX.Element }

export function VersionDrawer(p: { panel: VersionPanel; close(): void }) {
  const Page = p.panel.page
  return <Sheet open side="right" closeOnBackdropPress={!!p.panel.dismissOutside} accessibilityLabel={p.panel.title}
    popupStyle={{ width: Math.round(windowSize().width * .75) }}
    popupClass="bg-card" backdropClass="bg-overlay"
    onOpenChange={event => { if (!event.open) p.close() }}>
    <View class="flex-1 min-h-0">
      <View class="h-[55px] px-3 justify-center bg-form-nav">
        <Button testID="php-close-panel" class="flex-row items-center gap-3 h-8 self-start max-w-full focus-visible:outline"
          accessibilityLabel={t("close")} onPress={p.close}>
          <View class="size-6 justify-center items-center"><Glyph name="delete" size={16} /></View>
          <Text class="min-w-0 shrink text-base text-foreground" style={{ numberOfLines: 1 }}>
            {p.panel.title}
          </Text>
        </Button>
      </View>
      <Page />
      <MessageLayer modal />
    </View>
  </Sheet>
}
