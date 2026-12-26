import { Clipboard, openUrl, Scroll, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import { fail, notify } from "../core/Notification"
import { registerMessages, t } from "../lang"
import { button, Glyph } from "./UI"
import { MessageLayer } from "./UI/MessageLayer"

registerMessages("siteLinks", {
  title: ["Site Links", "站点链接"],
  copied: ["Link URL copied to clipboard!", "链接已复制到剪贴板"],
  open: ["Open", "打开"],
  copy: ["Copy", "复制"],
})
const text = (key: string) => t("siteLinks." + key)

export interface SiteLink {
  url: string
  disabled?: boolean
}

export function SiteLinkDialog(p: {
  prefix: string
  closeId: string
  links: SiteLink[]
  close(): void
  children?: JSX.Element
}) {
  const copy = async (url: string) => {
    const result = await Clipboard.writeText(url)
    notify(result === "failed" ? "clipboardError" : "siteLinks.copied", undefined, result === "failed")
  }
  const action = "h-8 px-4 items-center justify-center hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring"
  return <Dialog testID={p.prefix+"-links-dialog"} accessibilityLabel={text("title")} backdropClass="bg-black/50"
    onOpenChange={change => { if (!change.open) p.close() }}
    class="mx-auto rounded bg-form-surface p-4 shadow-lg"
    style={{width:Math.min(600,windowSize().width-36), marginTop:windowSize().height*.15}}>
    <View class="gap-4">
      <View class="flex-row h-6 items-center">
        <Text class="flex-1 text-lg text-foreground">{text("title")}</Text>
        <Button testID={p.closeId} accessibilityLabel={t("close")} onPress={p.close}
          class={button + " absolute -top-4 -right-4 size-12"}>
          <Glyph name="close" size={14} />
        </Button>
      </View>
      <Scroll testID={p.prefix+"-link-list"} bounces={false} style={{maxHeight:windowSize().height*.5}}>
        <View class="gap-[15px]">
          <Each of={p.links}>{(link, index) => <View class="h-8 flex-row items-center rounded border border-form-border bg-site-control">
            <Input testID={p.prefix+"-link-url-" + index()} value={link().url} readonly
              class="flex-1 min-w-0 h-[30px] px-[10px] text-sm text-foreground" />
            <View class="flex-row items-center h-[30px] border-l border-form-border bg-muted">
              <Button testID={p.prefix+"-link-copy-" + index()} class={action} onPress={() => void copy(link().url).catch(fail)}>
                <Text class="text-sm text-muted-foreground">{text("copy")}</Text>
              </Button>
              <Button testID={p.prefix+"-link-open-" + index()} disabled={link().disabled}
                class={action + (link().disabled ? " opacity-50" : "")}
                onPress={() => void openUrl(link().url).catch(fail)}>
                <Text class="text-sm text-muted-foreground">{text("open")}</Text>
              </Button>
            </View>
          </View>}</Each>
        </View>
      </Scroll>
      {p.children}
      <MessageLayer modal />
    </View>
  </Dialog>
}
