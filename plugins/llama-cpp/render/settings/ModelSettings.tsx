// FlyEnv c39c72d plugins/llamacpp/render/settings/ModelSettings.vue.
import { cleanup, effect, signal, Text, View } from "nsh"
import { Accordion } from "nsh/base"
import { confirm, Empty, Segments } from "../../../../src/components/UI"
import { LlamaCppT as T } from "../lang"
import type { RuntimeCapabilities, DeviceInfo } from "../../shared/launchOptions"
import { managedReference, modelFileKey, rankProjectors } from "../../shared/modelFile"
import type { ModelFileRef } from "../../shared/settings"
import type { Settings } from "./Controller"
import { CommandPreview } from "./CommandPreview"
import { Divider, FormItem, Hint, Section, SettingButton, SettingError, SettingInput, SettingSelect, actionsClass } from "./Form"
import { OptionFields, parsedExtras, withoutOption } from "./sections/OptionFields"
import { ChatSettings } from "./sections/ChatSettings"
import { SpeculationSettings } from "./sections/SpeculationSettings"

const sections = ["performance", "chat", "speculation", "sampling"] as const

export function ModelSettings(p: { state: Settings }) {
  const state = p.state
  const caps = signal<RuntimeCapabilities | undefined>(undefined)
  const devices = signal<DeviceInfo[]>([])
  const probeError = signal("")
  const expanded = signal<string[]>([])
  let probeGeneration = 0
  cleanup(() => { probeGeneration++ })
  effect(() => {
    const bin = state.runtime()?.bin
    const token = ++probeGeneration
    caps.set(undefined)
    devices.set([])
    probeError.set("")
    if (bin) {
      void state.capabilities(bin).then(
        value => { if (token === probeGeneration) caps.set(value) },
        error => { if (token === probeGeneration) probeError.set(String(error)) },
      )
      void state.devices(bin).then(
        rows => { if (token === probeGeneration) devices.set(rows) },
        error => { if (token === probeGeneration) probeError.set(String(error)) },
      )
    }
  })

  const profile = () => state.profile.value()!
  const extra = () => parsedExtras(profile().extraArgsText, caps())
    .find(option => option.canonicalName === "mmproj" && !option.negative)
  const currentRef = () => profile().multimodal.projector
  const selectedProjector = () => {
    const ref = currentRef()
    return ref?.kind === "managed" ? ref.fileKey : undefined
  }
  const externalPath = () => {
    const ref = currentRef()
    return ref?.kind === "external" ? ref.path : ""
  }
  const projectorFiles = () => {
    const model = state.model()
    return model ? rankProjectors(model, state.owner.models()) : []
  }
  const changeProjector = (ref?: ModelFileRef) => state.profile.change(next => { next.multimodal.projector = ref })
  const changeProjectorMode = (mode: string) => {
    if (mode === "unset" || mode === "text" || mode === "projector")
      state.profile.change(next => { next.multimodal.mode = mode })
  }
  const chooseProjector = (key: string) => {
    const picked = projectorFiles().find(candidate => modelFileKey(candidate.file) === key)
    changeProjector(picked ? managedReference(picked.file) : undefined)
  }
  const pickProjector = () => state.chooseFile("projector", changeProjector)
  const viewRepository = async () => {
    const item = state.model()
    if (item && await state.canLeave() && state.model()?.localPath === item.localPath)
      state.owner.openRepository(item)
  }
  const move = async () => {
    const option = extra()
    if (!option?.values[0]) return
    const source = profile().extraArgsText
    await state.moveProjector(option.values[0], ref => {
      state.profile.change(next => {
        if (next.extraArgsText !== source) return
        next.multimodal = { ...next.multimodal, mode: "projector", projector: ref }
        next.extraArgsText = withoutOption(source, option)
      })
    })
  }

  const changedFile = () => {
    const item = state.model()
    const fingerprint = profile().fingerprint
    return !!item && !!fingerprint && (item.size !== fingerprint.size || item.sha256 !== fingerprint.sha256 ||
      (fingerprint.mtimeMs !== undefined && item.mtimeMs !== fingerprint.mtimeMs))
  }
  const confirmReplacement = async () => {
    const item = state.model()
    const token = state.profile.token()
    if (!item || !await confirm(T("confirmReplacement"), T("replacement") + " " + item.localPath)) return
    if (token !== state.profile.token() || state.model() !== item) return
    const ref = managedReference(item)
    state.profile.change(next => { next.fingerprint = ref.fingerprint })
  }
  const settingsError = () => state.error() || probeError()
  const repositoryAction = () => <SettingButton kind="link" label={T("viewRepository")} disabled={state.busy()}
    press={() => void viewRepository()} />

  return <If when={!!state.profile.value() && !!state.model()} else={<Empty label={state.error() || T("noLocalModels")} />}>
    <FormItem title={T("selectedModel")}>
      <SettingSelect id="llama-settings-model" label={T("selectedModel")} value={state.modelKey()}
        disabled={state.busy()} searchable
        items={state.models().map(item => ({ value: modelFileKey(item), title: item.path + " · " + item.repoId }))}
        change={key => { if (key !== state.modelKey()) void state.openModel(key) }} />
      <If when={!state.selected()}>
        <View class="mt-3"><SettingButton id="llama-settings-service-model" label={T("setServiceModel")}
          disabled={state.busy()} press={() => void state.setServiceModel()} /></View>
      </If>
    </FormItem>
    <If when={changedFile()}>
      <View class="mb-6">
        <SettingError text={T("replacement")} warning>
          <SettingButton id="llama-settings-model-replacement" label={T("confirmReplacement")}
            disabled={state.busy()} press={() => void confirmReplacement()} />
        </SettingError>
      </View>
    </If>
    <FormItem title={T("runtime")}>
      <SettingSelect id="llama-settings-runtime" label={T("runtime")} value={state.runtimeBin()}
        disabled={state.busy()} placeholder={T("noRuntime")}
        items={state.owner.runtimes().map(runtime => ({
          value: runtime.bin, title: runtime.version + " · " + (runtime.components?.backend ?? "metal"),
        }))}
        change={state.runtimeBin.set} />
      <Hint text={T("checkTarget")} />
    </FormItem>
    <Divider title={T("basic")} />
    <OptionFields state={state} caps={caps()} devices={devices()} group="base" />
    <Divider title={T("projector")} />
    <FormItem>
      <Segments joined onCard id="llama-settings-projector-mode" value={profile().multimodal.mode}
        onChange={changeProjectorMode} items={[
          { value: "unset", title: T("unset"), disabled: state.busy() || !!extra() },
          { value: "text", title: T("textOnly"), disabled: state.busy() || !!extra() },
          { value: "projector", title: T("useProjector"), disabled: state.busy() || !!extra() },
        ]} />
      <Hint text={T("projectorHint")} />
    </FormItem>
    <If when={!!extra()} else={
      <If when={profile().multimodal.mode === "projector"} else={<View class="-mt-3 mb-6">{repositoryAction()}</View>}>
        <FormItem title={T("projector")}>
          <View class="gap-2">
            <SettingSelect id="llama-settings-projector" label={T("projector")}
              value={selectedProjector()} disabled={state.busy()} searchable cleanable
              items={projectorFiles().map(candidate => ({
                value: modelFileKey(candidate.file), title: candidate.file.path + " · " + candidate.file.repoId,
              }))}
              change={chooseProjector} />
            <SettingButton id="llama-settings-projector-file" label={T("chooseFile")}
              disabled={state.busy()} press={() => void pickProjector()} />
          </View>
          <If when={!!externalPath()}><Hint text={externalPath()} /></If>
          <View class={"mt-2 " + actionsClass}>
            <Hint text={T("candidateHint")} />{repositoryAction()}
          </View>
        </FormItem>
      </If>
    }>
      <FormItem title={T("projector")}>
        <View class="flex-row flex-wrap gap-2">
          <Text class="rounded bg-primary/10 px-2 py-1 text-xs text-primary">{T("sourceExtra")}</Text>
          <Text class="text-sm text-foreground">{extra()?.values[0]}</Text>
        </View>
        <View class={"mt-3 " + actionsClass}>
          <SettingButton id="llama-settings-projector-move" label={T("moveToForm")}
            disabled={state.busy()} press={() => void move()} />
          <SettingButton label={T("viewRepository")} disabled={state.busy()} press={() => void viewRepository()} />
        </View>
      </FormItem>
    </If>
    <If when={profile().multimodal.mode === "projector" || !!extra()}>
      <OptionFields state={state} caps={caps()} devices={devices()} group="multimodal" />
    </If>
    <Accordion multiple class="mt-5 border-t border-border" value={expanded()} onChange={event => expanded.set(event.value)}>
      <Each of={[...sections]}>{group => <Section id={group()} title={T(group())} opened={expanded().includes(group())}>
        <If when={group() === "performance"}>
          <OptionFields state={state} caps={caps()} devices={devices()} group="performance" />
        </If>
        <If when={group() === "chat"}><ChatSettings state={state} caps={caps()} /></If>
        <If when={group() === "speculation"}><SpeculationSettings state={state} caps={caps()} devices={devices()} /></If>
        <If when={group() === "sampling"}>
          <View class="mb-4"><Hint text={T("samplingHint")} /></View>
          <OptionFields state={state} caps={caps()} devices={devices()} group="sampling" />
        </If>
      </Section>}</Each>
    </Accordion>
    <View class="mt-6">
      <Divider title={T("extraArguments")} />
      <SettingInput id="llama-settings-extra-args" label={T("extraArguments")} placeholder="--no-mmap"
        rows={5} value={profile().extraArgsText} disabled={state.busy()}
        change={text => state.profile.change(next => { next.extraArgsText = text })} />
      <Hint text={T("extraHint")} />
    </View>
    <If when={!!settingsError()}>
      <View class="mt-4"><SettingError text={settingsError()} /></View>
    </If>
    <If when={!!state.runtime()}>
      <CommandPreview state={state} bin={state.runtimeBin()} />
    </If>
  </If>
}
