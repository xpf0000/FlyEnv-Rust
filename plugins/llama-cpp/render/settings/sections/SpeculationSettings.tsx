// FlyEnv c39c72d plugins/llamacpp/render/settings/sections/SpeculationSettings.vue.
import { View, Text } from "nsh"
import { LlamaCppT as T } from "../../lang"
import type { RuntimeCapabilities, DeviceInfo } from "../../../shared/launchOptions"
import { describeModelFile, managedReference, modelFileKey } from "../../../shared/modelFile"
import type { ModelProfile } from "../../../shared/settings"
import type { Settings } from "../Controller"
import { FormGrid, FormItem, Hint, SettingButton, SettingNumber, SettingSelect } from "../Form"
import { DeviceField } from "./OptionFields"

type Mode = ModelProfile["speculation"]["mode"]
const modes = [
  { value: "draft", strategy: "draft-simple", title: "Draft" },
  { value: "mtp", strategy: "draft-mtp", title: "MTP" },
  { value: "ngram", strategy: "ngram-simple", title: "Ngram" },
]

export function SpeculationSettings(p: { state: Settings; caps?: RuntimeCapabilities; devices?: DeviceInfo[] }) {
  const state = p.state
  const profile = () => state.profile.value()!
  const from = () => profile().speculation
  const mode = () => from().mode
  const specType = () => p.caps?.byAlias["--spec-type"]
  const supports = (strategy: string) => !!specType() &&
    (!specType()?.values?.length || !!specType()?.values?.includes(strategy))
  const backend = () => profile().backendOverrides[state.backend()]
  const files = () => state.owner.models().filter(file => ["main", "draft-or-mtp"].includes(describeModelFile(file).role))
  const managed = () => {
    const s = from()
    return s.mode === "draft" && s.file.kind === "managed" ? s.file.fileKey : undefined
  }
  const external = () => {
    const s = from()
    return s.mode === "draft" && s.file.kind === "external" ? s.file.path : ""
  }
  const number = (field: "threads" | "maxTokens" | "minTokens" | "size") => {
    const s = from()
    if (field === "threads") return s.mode === "draft" ? s.threads : undefined
    if (field === "size") return s.mode === "ngram" ? s.size : undefined
    return s.mode === "draft" || s.mode === "mtp" ? s[field] : undefined
  }
  const changeNumber = (field: "threads" | "maxTokens" | "minTokens" | "size", value?: number) =>
    state.profile.change(next => {
      const s = next.speculation
      if (s.mode === "draft" && field === "threads") s.threads = value
      else if (s.mode === "ngram" && field === "size") s.size = value
      else if ((s.mode === "draft" || s.mode === "mtp") && (field === "maxTokens" || field === "minTokens"))
        s[field] = value
    })
  const chooseMode = (selected: string) => state.profile.change(next => {
    const chosen = selected as Mode
    next.speculation = chosen === "draft" ? { mode: chosen, file: { kind: "external", path: "" } } :
      chosen === "mtp" || chosen === "ngram" ? { mode: chosen } : { mode: chosen === "none" ? "none" : "default" }
  })
  return <>
    <Hint text={T("speculationHint")} />
    <FormGrid>{width => <>
      <FormItem title={T("speculation")} width={width}>
        <SettingSelect id="llama-settings-speculation-mode" label={T("speculation")} value={mode()}
          disabled={state.busy()} change={chooseMode} items={[
            { value: "default", title: T("defaultValue") },
            { value: "none", title: T("disabledValue") },
            ...modes.map(mode => ({ value: mode.value, title: mode.title, disabled: !supports(mode.strategy) })),
          ]} />
      </FormItem>
      <If when={mode() === "draft"}>
        <FormItem title={T("draftFile")}>
          <View class="gap-2">
            <SettingSelect id="llama-settings-draft-file" label={T("draftFile")} value={managed()}
              searchable cleanable disabled={state.busy()}
              items={files().map(file => ({ value: modelFileKey(file), title: file.path + " · " + file.repoId }))}
              change={key => {
                const file = files().find(row => modelFileKey(row) === key)
                state.profile.change(next => {
                  if (next.speculation.mode === "draft")
                    next.speculation.file = file ? managedReference(file) : { kind: "external", path: "" }
                })
              }} />
            <If when={!!external()}><Text class="text-xs text-foreground">{external()}</Text></If>
            <SettingButton id="llama-settings-draft-file-choose" label={T("chooseFile")}
              disabled={state.busy()} press={() => void state.chooseFile("draft", file => state.profile.change(next => {
                if (next.speculation.mode === "draft") next.speculation.file = file
              }))} />
          </View>
        </FormItem>
        <FormItem title={T("draftThreads")} width={width}>
          <SettingNumber label={T("draftThreads")} value={number("threads")} min={1} max={512}
            disabled={state.busy()} change={value => changeNumber("threads", value)} />
        </FormItem>
        <If when={state.backend() !== "cpu"}>
          <FormItem title={T("draftGpu")} width={width}>
            <SettingNumber label={T("draftGpu")} min={0} max={999}
              value={typeof backend()?.draftGpuLayers === "number" ? backend()?.draftGpuLayers as number : undefined}
              disabled={state.busy()} change={value => state.profile.change(next => {
                const config = next.backendOverrides[state.backend()] ??= {}
                config.draftGpuLayers = value
              })} />
          </FormItem>
          <FormItem title={T("draftDevice")} width={width}>
            <DeviceField label={T("draftDevice")} value={backend()?.draftDevice} devices={p.devices}
              disabled={state.busy()} change={value => state.profile.change(next => {
                const config = next.backendOverrides[state.backend()] ??= {}
                config.draftDevice = value
              })} />
          </FormItem>
        </If>
      </If>
      <If when={mode() === "draft" || mode() === "mtp"}>
        <FormItem title={T("draftMax")} width={width}>
          <SettingNumber label={T("draftMax")} min={0} value={number("maxTokens")}
            disabled={state.busy()} change={value => changeNumber("maxTokens", value)} />
        </FormItem>
        <FormItem title={T("draftMin")} width={width}>
          <SettingNumber label={T("draftMin")} min={0} value={number("minTokens")}
            disabled={state.busy()} change={value => changeNumber("minTokens", value)} />
        </FormItem>
      </If>
      <If when={mode() === "ngram"}>
        <FormItem title={T("ngramSize")} width={width}>
          <SettingNumber label={T("ngramSize")} min={1} value={number("size")}
            disabled={state.busy()} change={value => changeNumber("size", value)} />
        </FormItem>
      </If>
    </>}</FormGrid>
  </>
}
