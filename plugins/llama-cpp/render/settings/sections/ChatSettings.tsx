// FlyEnv c39c72d plugins/llamacpp/render/settings/sections/ChatSettings.vue.
import { effect, signal, Text, View } from "nsh"
import { LlamaCppT as T } from "../../lang"
import type { RuntimeCapabilities } from "../../../shared/launchOptions"
import type { Settings } from "../Controller"
import { FormItem, Hint, SettingButton, SettingInput, SettingSelect } from "../Form"
import { OptionFields } from "./OptionFields"

export function ChatSettings(p: { state: Settings; caps?: RuntimeCapabilities }) {
  const state = p.state
  const profile = () => state.profile.value()!
  const template = () => profile().chat.template
  const jsonText = signal("")
  let generation = -1
  effect(() => {
    const current = profile()
    if (generation !== state.profile.token()) {
      generation = state.profile.token()
      jsonText.set(current.chat.templateKwargs === undefined ? "" : JSON.stringify(current.chat.templateKwargs, null, 2))
      state.chatError.set("")
    }
  })

  const changeKind = (kind: string) => state.profile.change(next => {
    next.chat.template = kind === "builtin" ? { kind, name: "" } :
      kind === "file" ? { kind, file: { kind: "external", path: "" } } : { kind: "model" }
  })
  const rawFile = () => {
    const current = template()
    if (current.kind !== "file") return ""
    return current.file.kind === "external" ? current.file.path : current.file.fileKey
  }
  const chooseFile = () => state.chooseFile("template", file => state.profile.change(next => {
    next.chat.template = { kind: "file", file }
    next.chat.jinja = true
  }))
  const kwargs = (value: string) => {
    jsonText.set(value)
    try {
      const parsed = value.trim() ? JSON.parse(value) : undefined
      if (parsed !== undefined && (!parsed || typeof parsed !== "object" || Array.isArray(parsed)))
        throw new Error(T("jsonObjectRequired"))
      state.chatError.set("")
      state.profile.change(next => { next.chat.templateKwargs = parsed })
    } catch (cause) {
      state.chatError.set(cause instanceof Error ? cause.message : T("jsonObjectRequired"))
    }
  }

  return <>
    <OptionFields state={state} caps={p.caps} group="chat">{width =>
      <FormItem title={T("templateSource")} width={width}>
        <SettingSelect label={T("templateSource")} id="llama-settings-template-source" value={template().kind}
          disabled={state.busy()} change={changeKind} items={[
            { value: "model", title: T("modelTemplate") },
            { value: "builtin", title: T("namedTemplate") },
            { value: "file", title: T("localTemplate") },
          ]} />
      </FormItem>}
    </OptionFields>
    <If when={template().kind === "builtin"}>
      <FormItem title={T("namedTemplate")}>
        <SettingInput label={T("namedTemplate")} id="llama-settings-template-name" placeholder="chatml"
          value={template().kind === "builtin" ? (template() as { name: string }).name : ""}
          disabled={state.busy()} change={name => state.profile.change(next => {
            if (next.chat.template.kind === "builtin") next.chat.template.name = name
          })} />
      </FormItem>
    </If>
    <If when={template().kind === "file"}>
      <FormItem title={T("localTemplate")}>
        <View class="gap-2">
          <Text class="text-xs text-foreground">{rawFile()}</Text>
          <SettingButton id="llama-settings-template-file" label={T("chooseFile")}
            disabled={state.busy()} press={() => void chooseFile()} />
        </View>
      </FormItem>
    </If>
    <FormItem title={T("templateParameters")}>
      <SettingInput id="llama-settings-template-kwargs" label={T("templateParameters")}
        rows={4} value={jsonText()} disabled={state.busy()} placeholder="{}" change={kwargs} />
      <Hint text={T("templateHint")} />
      <If when={!!state.chatError()}>
        <Text class="mt-2 text-xs text-destructive">{state.chatError()}</Text>
      </If>
    </FormItem>
  </>
}
