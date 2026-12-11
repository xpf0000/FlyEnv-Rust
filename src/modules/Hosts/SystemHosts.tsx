import { cleanup, signal, Text, View, windowSize } from "nsh"
import { Editor, Sheet } from "nsh/base"
import { Action, editorLook, Empty, IconButton } from "../../components/UI"
import { t } from "../../lang"
import { siteText as text } from "./lang"
import type { SystemHostsPreview } from "./Wire"

type Tab = "currentFile" | "plannedEntries" | "mergedFile"

export function SystemHosts(p: { read(): Promise<SystemHostsPreview>; close(): void }) {
  const tab = signal<Tab>("currentFile")
  const data = signal<SystemHostsPreview | undefined>(undefined)
  const loading = signal(false)
  const error = signal("")
  let active = true
  cleanup(() => { active = false })
  const refresh = async () => {
    if (loading()) return
    loading.set(true)
    error.set("")
    try {
      const result = await p.read()
      if (active) data.set(result)
    } catch (cause) {
      if (active) {
        data.set(undefined)
        error.set(cause instanceof Error ? cause.message : String(cause))
      }
    } finally {
      if (active) loading.set(false)
    }
  }
  const value = () => {
    const result = data()
    if (!result) return ""
    if (tab() === "currentFile") return result.content
    return (tab() === "plannedEntries" ? result.entries : result.merged) ?? ""
  }
  const available = () => {
    const result = data()
    if (!result) return false
    if (tab() === "currentFile") return true
    return (tab() === "plannedEntries" ? result.entries : result.merged) != null
  }
  void refresh()
  return <Sheet open side="right" accessibilityLabel={text("openHosts")} backdropClass="bg-overlay"
    popupClass="bg-card" popupStyle={{width: Math.min(windowSize().width, Math.max(320, windowSize().width * .75))}}
    onOpenChange={event => { if (!event.open) p.close() }}>
    <View class="min-h-0 flex-1">
      <View class="flex-row flex-wrap items-center gap-3 border-b border-border p-3">
        <IconButton name="close" id="hosts-close" label={t("close")} onPress={p.close} />
        <Text class="flex-1 text-base font-semibold text-foreground">{text("openHosts")}</Text>
        <Action id="hosts-refresh" label={t("refresh")} disabled={loading()} onPress={() => void refresh()} />
      </View>
      <Text class="px-3 pt-2 text-sm text-muted-foreground">{text("hostsReadOnly")}</Text>
      <If when={!!data()}>
        <Text class="select-text px-3 pt-1 text-sm text-muted-foreground">{data()?.path}</Text>
        <View class="flex-row flex-wrap gap-2 border-b border-border p-3">
          {(["currentFile","plannedEntries","mergedFile"] as const).map(key =>
            <Action id={"hosts-" + key} label={text(key)} disabled={tab() === key}
              onPress={() => tab.set(key)} />)}
        </View>
      </If>
      <If when={!!error()}>
        <Text accessibilityLiveRegion="assertive" class="select-text p-3 text-sm text-destructive">{error()}</Text>
      </If>
      <If when={!!data()?.error}>
        <Text accessibilityLiveRegion="polite" class="select-text p-3 text-sm text-destructive">{data()?.error}</Text>
      </If>
      <If when={loading()} else={<If when={available()}>
        <If when={tab() === "mergedFile"}>
          <Text class="px-3 py-1 text-sm text-muted-foreground">{text(data()?.merged === data()?.content ? "hostsSame" : "hostsChanged")}</Text>
        </If>
        <If when={value().length > 0} else={<Empty label={text(tab() === "plannedEntries" ? "noHostEntries" : "emptyHostsFile")} />}>
          <Editor testID="hosts-content" value={value()} readOnly lineNumbers softWrap {...editorLook}/>
        </If>
      </If>}>
        <Empty label={t("loading")} />
      </If>
    </View>
  </Sheet>
}
