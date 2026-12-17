// FlyEnv c39c72d plugins/llamacpp/render/settings/ServiceSettings.vue.
import { signal, View } from "nsh"
import { LlamaCppT as T } from "../lang"
import type { Settings } from "./Controller"
import { locale } from "../../../../src/lang"
import { FormGrid, FormItem, Hint, SettingButton, SettingError, SettingInput, SettingNumber, actionsClass } from "./Form"

export function ServiceSettings(p: { state: Settings }) {
  const state = p.state
  const revealKey = signal(false)
  const value = state.service.value
  return <If when={!!value()}>
    <FormGrid>{width => <>
      <FormItem title={T("host")} width={width}>
        <SettingInput id="llama-settings-host" label={T("host")} value={value()!.host}
          disabled={state.busy()} change={host => state.service.change(next => { next.host = host })} />
        <Hint text={T("nonLoopbackNote")} />
      </FormItem>
      <FormItem title={T("port")} width={width}>
        <SettingNumber id="llama-settings-port" label={T("port")} value={value()!.port}
          min={1} max={65535} disabled={state.busy()} change={port =>
            state.service.change(next => { next.port = port ?? 0 })} />
      </FormItem>
      <FormItem title={T("modelsDirectory")}>
        <SettingInput id="llama-settings-directory" label={T("modelsDirectory")}
          value={value()!.modelsDirectory ?? state.defaultRoot()} />
        <View class={"mt-3 " + actionsClass}>
          <SettingButton id="llama-settings-directory-choose" label={T("chooseFolder")} disabled={state.busy()}
            press={() => void state.chooseDirectory()} />
          <If when={!!value()!.modelsDirectory}>
            <SettingButton id="llama-settings-directory-default" label={T("useDefaultFolder")} disabled={state.busy()}
              press={() => state.service.change(next => { delete next.modelsDirectory })} />
          </If>
        </View>
        <Hint text={T("modelsDirectoryHint")} />
      </FormItem>
      <FormItem title={T("apiKeyFile")}>
        <SettingInput id="llama-settings-key-path" label={T("apiKeyFile")} value={value()!.apiKeyFile ?? ""} />
      </FormItem>
      <FormItem title={T("newApiKey")}>
        <View class="flex-row items-center gap-2">
          <View class="min-w-0 flex-1">
            <SettingInput id="llama-settings-key" label={T("apiKey")} value={state.apiKey()}
              masked={!revealKey()} disabled={state.busy()} change={state.apiKey.set} />
          </View>
          <SettingButton id="llama-settings-key-visibility" label={locale() === "zh-CN" ? (revealKey() ? "隐藏密钥" : "显示密钥") : (revealKey() ? "Hide key" : "Show key")}
            press={() => revealKey.set(!revealKey())} />
        </View>
        <View class={"mt-3 " + actionsClass}>
          <SettingButton id="llama-settings-key-generate" label={T("generateKey")}
            disabled={state.busy()} press={state.generateKey} />
          <SettingButton id="llama-settings-key-create" label={T("createKeyFile")}
            disabled={state.busy() || state.apiKey().length < 16} press={() => void state.createKey()} />
        </View>
      </FormItem>
      <If when={!!state.error()}><SettingError text={state.error()} /></If>
    </>}</FormGrid>
  </If>
}
