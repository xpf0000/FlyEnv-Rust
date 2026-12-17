// FlyEnv c39c72d plugins/llamacpp/render/Index.vue, Service tool-left slot.
import { Clipboard, signal, Text, View } from "nsh"
import { Button, Popover } from "nsh/base"
import { button, Tip } from "../../../src/components/UI"
import { fail, notify } from "../../../src/core/Notification"
import { isGGUFShardPath, isStandaloneGGUFPath } from "../shared/modelFile"
import type { RuntimeObservation, ServiceSettings } from "../shared/settings"
import type { LocalModel } from "../shared/types"
import { LlamaCppT as T } from "./lang"
import { SettingSelect } from "./settings/Form"

export type ActiveLaunch = {
  endpoint: string
  dependencies?: { role: string; path: string }[]
}

export function ServiceTools(p: {
  selected?: LocalModel
  models: LocalModel[]
  service?: ServiceSettings
  active: ActiveLaunch | null
  observed?: RuntimeObservation
  running: boolean
  busy: boolean
  configure(): void
  select(model: LocalModel): void
}) {
  const open = signal(false)
  const choices = () => p.models.filter(item => !isGGUFShardPath(item.path) &&
    (item.standalone ?? isStandaloneGGUFPath(item.path, item.repoId)))
  const savedEndpoint = () => {
    const host = p.service?.host ?? "127.0.0.1"
    return "http://" + (host.includes(":") ? "[" + host + "]" : host) + ":" + (p.service?.port ?? 8080) + "/v1"
  }
  const endpoint = () => p.active && p.running ? p.active.endpoint + "/v1" : savedEndpoint()
  const projector = () => p.active?.dependencies?.find(item => item.role === "projector")
  const detail = () => [projector()?.path, T("modalities") + ": " +
    (p.observed?.modalities?.join(", ") ?? T("unverified"))].filter(Boolean).join(" · ")
  async function copyEndpoint() {
    try {
      if (await Clipboard.writeText(endpoint()) === "failed") notify("clipboardError", undefined, true)
      else notify("copied")
    } catch (cause) { fail(cause) }
  }
  const link = button + " min-w-0 h-8 shrink-0 items-center px-0"
  return <View class="ml-4 flex-row min-w-0 flex-1 items-center gap-3">
    <If when={!!p.active && p.running}>
      <Button class="shrink-0 h-6 px-2 rounded border border-success/30 bg-success/10"
        testID="llama-launch-summary" tooltip={<Tip text={detail()} />}>
        <Text class="text-xs text-success">{T(projector() ? "projectorLoaded" : "textOnly")}</Text>
      </Button>
    </If>
    <Button testID="llama-service-configure" class={link} onPress={p.configure}>
      <Text class="text-sm text-primary">{T("configure")}</Text>
    </Button>
    <Popover open={open()} onOpenChange={event => open.set(event.open)} placement="bottom" align="center" offset={8}
      popupClass="rounded border border-border bg-popover shadow-md p-3"
      trigger={<Button testID="llama-selected-model" class="h-8 min-w-0 flex-shrink items-start justify-center focus-visible:ring-2 focus-visible:ring-ring" hasPopup expanded={open()}>
        <Text class="text-sm text-[#e6a23c]" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
          {T("selectedModel")}: {p.selected?.path ?? T("none")}
        </Text>
      </Button>}>
      <View class="w-[456px] max-w-full">
        <View class="border border-border rounded">
          <Description title={T("selectedModel")}>
            <SettingSelect id="llama-service-model-select" label={T("selectedModel")} value={p.selected?.localPath}
              placeholder={T("none")} searchable disabled={p.busy}
              items={choices().map(item => ({ value: item.localPath, title: item.path }))} change={path => {
                const item = choices().find(choice => choice.localPath === path)
                if (item) p.select(item)
              }} />
          </Description>
          <Description title={T("endpoint")} border><Text class="text-sm text-foreground">{endpoint()}</Text></Description>
          <If when={endpoint() !== savedEndpoint()}>
            <Description title={T("nextConfiguration")} border><Text class="text-sm text-foreground">{savedEndpoint()}</Text></Description>
          </If>
        </View>
        <Button testID="llama-copy-endpoint" class={button + " h-6 mt-3 px-3 self-start border border-border"}
          onPress={() => void copyEndpoint()}><Text class="text-xs text-foreground">{T("copyEndpoint")}</Text></Button>
      </View>
    </Popover>
  </View>
}

function Description(p: { title: string; border?: boolean; children: import("nsh").JSX.Element }) {
  return <View class={"min-h-9 flex-row items-stretch" + (p.border ? " border-t border-border" : "")}>
    <View class="w-[236px] shrink-0 px-3 py-2 justify-center bg-accent border-r border-border">
      <Text class="text-sm font-medium text-foreground">{p.title}</Text>
    </View>
    <View class="flex-1 min-w-0 px-3 py-2 justify-center">{p.children}</View>
  </View>
}
