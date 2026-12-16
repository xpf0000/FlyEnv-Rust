// FlyEnv c39c72d plugins/ntp-server/render/Config.vue and Conf/commonItem.vue
import { Image, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Input } from "nsh/base"
import type { ModuleClient } from "../../../bridge/ModuleClient"
import { Configuration } from "../../../components/Conf"
import { button, ChoiceField, Glyph, panel, Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import type { DocumentController } from "../../../core/Module/DocumentController"
import type { NtpSettings } from "../config"
import { Clock } from "./Clock"
import { commonDraft } from "./draft"
import { t } from "./lang"
import type { SettingsController } from "./settings"

function Field(p: { name: string; width: number; children: JSX.Element }) {
  const help = () => t(p.name + "Help")
  return <View class="min-w-0 rounded border border-border bg-card shadow-sm" style={{ width: p.width }}>
    <View class="h-[53.5px] flex-row items-center justify-between gap-2 border-b border-border px-3">
      <Text class="flex-1 text-sm text-foreground select-text" style={{ numberOfLines: 1 }}>{t(p.name)}</Text>
      <View focusable accessibilityLabel={help()} tooltip={<Tip text={help()} fileTool />} class="opacity-70">
        <Glyph name="Question" size={15} />
      </View>
    </View>
    <View class="p-5">{p.children}</View>
  </View>
}

function Entry(p: { name: string; value: string; onChange(value: string): void }) {
  return <Input testID={"ntp-" + p.name} accessibilityLabel={t(p.name)}
    value={p.value} autoCorrect={false} autoCapitalize="none"
    class="h-8 min-w-0 rounded border border-input px-[11px] text-sm text-foreground focus:border-primary"
    onChange={e => p.onChange(e.value.trim())} />
}

function ErrorAlert(p: { message: string }) {
  return <View class="rounded px-4 py-2 bg-error-alert">
    <Text testID="ntp-config-error" accessibilityLiveRegion="assertive" class="text-sm leading-6 text-error-label">{p.message}</Text>
  </View>
}

function Common(p: { document: DocumentController }) {
  const { settings, portInput, upstreamInput, draftError, change, port, upstream } = commonDraft(p.document)
  const width = signal(0)
  const columns = () => {
    const w = windowSize().width
    return w >= 1536 ? 5 : w >= 1280 ? 4 : w >= 1024 ? 3 : 2
  }
  const size = () => Math.max(1, (width() + 16) / columns() - 16)
  const modes = ["real", "offset", "frozen"] as const
  const choices = () => [{ value: "true", title: t("enabled") }, { value: "false", title: t("disabled") }]
  return <Scroll testID="ntp-common" class="flex-1 min-h-0">
    <View class="p-6">
      <If when={!!settings()}>
        <View class="flex-row flex-wrap gap-4" onLayout={e => width.set(e.bounds.size.width)}>
          <Field name="clockMode" width={size()}>
            <ChoiceField id="ntp-clockMode" dropdown fill label={t("clockMode")} value={settings()!.mode}
              items={modes.map(value => ({ value, title: t(value) }))}
              onChange={value => change({ mode: value as NtpSettings["mode"] })} />
          </Field>
          <Field name="listenHost" width={size()}>
            <Entry name="listenHost" value={settings()!.host} onChange={host => change({ host })} />
          </Field>
          <Field name="listenPort" width={size()}>
            <Entry name="listenPort" value={portInput()} onChange={port} />
          </Field>
          <Field name="logRequests" width={size()}>
            <ChoiceField id="ntp-logRequests" dropdown fill label={t("logRequests")}
              value={String(settings()!.logRequests)} items={choices()} onChange={v => change({ logRequests: v === "true" })} />
          </Field>
          <If when={settings()?.mode === "real"}>
            <Field name="upstreamSync" width={size()}>
              <ChoiceField id="ntp-upstreamSync" dropdown fill label={t("upstreamSync")}
                value={String(settings()!.upstreamEnabled)} items={choices()} onChange={v => change({ upstreamEnabled: v === "true" })} />
            </Field>
            <If when={settings()?.upstreamEnabled}>
              <Field name="upstreamServers" width={size()}>
                <Entry name="upstreamServers" value={upstreamInput()} onChange={upstream} />
              </Field>
            </If>
          </If>
        </View>
        <If when={settings()?.mode !== "real"}>
          <Clock width={size() * 2 + 16} form={settings()!} change={change} />
        </If>
      </If>
      <If when={!!draftError()}><ErrorAlert message={draftError()} /></If>
    </View>
  </Scroll>
}

export function Config(p: { client: ModuleClient; controller: SettingsController }) {
  const { document, error, busy, prepareConfig } = p.controller
  void prepareConfig()
  return <If when={!!document.file() && !busy() && !error()} else={
    <View class="flex-1">
      <If when={!!error()} else={
        <Image src={icon("Loading")} class={"size-6 m-auto tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
      }>
        <ErrorAlert message={t("readError") + " " + error()} />
        <Button testID="ntp-config-retry" class={button + " h-8 mt-3 px-[15px] border border-border bg-card"}
          onPress={() => void prepareConfig()}>
          <Text class="text-sm text-foreground">{t("reload")}</Text>
        </Button>
      </If>
    </View>
  }>
    <View class={panel + " shadow-sm"}>
      <Configuration editorId="ntp-config-editor" fileOnly fileCard language="json"
        document={document} tools={p.client.configTools} common={() => <Common document={document} />} />
    </View>
  </If>
}
