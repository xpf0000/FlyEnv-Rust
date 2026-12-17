// FlyEnv c39c72d plugins/llamacpp/render/settings/Index.vue.
import { Scroll, signal, View } from "nsh"
import { Header, panel, Segments } from "../../../../src/components/UI"
import { clone } from "../../shared/settings"
import { LlamaCppT as T } from "../lang"
import { settingsController, type SettingsOwner } from "./Controller"
import { SettingButton, actionsClass } from "./Form"
import { LegacyImport } from "./LegacyImport"
import { ModelSettings } from "./ModelSettings"
import { ServiceSettings } from "./ServiceSettings"

export function createLlamaSettings(owner: SettingsOwner) {
  const state = settingsController(owner)
  const importing = signal(false)
  const openImport = async () => {
    if (!importing() && await state.canLeave() && owner.active?.() !== false) importing.set(true)
  }
  const defaults = () => state.profile.change(profile => {
    profile.base = clone(state.snapshot()?.initialBase ?? {})
    profile.backendOverrides = {
      cpu: { gpuLayers: 0 }, cuda: { gpuLayers: 0 }, vulkan: { gpuLayers: 0 }, metal: { gpuLayers: 0 },
    }
    profile.multimodal = { mode: "unset" }
    profile.performance = {}
    profile.chat = { template: { kind: "model" } }
    profile.speculation = { mode: "default" }
    profile.sampling = {}
    profile.extraArgsText = ""
    state.chatError.set("")
  }, true)
  const canApply = () => !!owner.currentRuntime() && (state.section() === "service" ||
    (state.selected() && state.runtime()?.bin === owner.currentRuntime()?.bin))
  const hasDraft = () => state.section() === "service" ? !!state.service.value() : !!state.profile.value() && !!state.model()
  const SettingsPage = () => {
    void state.initialize()
    return <View class={panel}>
      <Header right={<SettingButton id="llama-legacy-import" label={T("legacyImport")}
        disabled={state.busy() || importing()} press={() => void openImport()} />}>
        <Segments joined onCard id="llama-settings-tabs" value={state.section()} onChange={value => void state.chooseSection(value)}
          items={[
            { value: "service", title: T("serviceSettings"), disabled: state.busy() },
            { value: "model", title: T("modelSettings"), disabled: state.busy() },
          ]} />
      </Header>
      <Scroll class="flex-1 min-h-0" testID="llama-settings-scroll">
        <View class="w-full max-w-[880px] p-6">
          <If when={state.section() === "service"} else={<ModelSettings state={state} />}>
            <ServiceSettings state={state} />
          </If>
        </View>
      </Scroll>
      <If when={hasDraft()}>
        <View class="flex-row items-center flex-wrap justify-between gap-3 px-6 py-4 border-t border-border"
          testID="llama-settings-footer">
          <View class={actionsClass}>
            <If when={state.section() === "model"}>
              <SettingButton id="llama-settings-defaults" label={T("restoreDefaults")}
                disabled={state.busy()} press={defaults} />
            </If>
            <SettingButton id="llama-settings-discard" label={T("discard")}
              disabled={state.busy() || (state.section() === "model" && !state.dirty())} press={state.discard} />
          </View>
          <View class={actionsClass}>
            <SettingButton id="llama-settings-save" label={T("save")} kind="primary"
              disabled={state.busy()} press={() => void state.save()} />
            <If when={canApply()}>
              <SettingButton id="llama-settings-apply" label={T(owner.running() ? "saveAndRestart" : "saveAndStart")}
                disabled={state.busy()} press={() => void state.apply()} />
            </If>
          </View>
        </View>
      </If>
      <If when={importing()}>
        <LegacyImport state={state} close={() => importing.set(false)} />
      </If>
    </View>
  }
  return {
    page: SettingsPage, dirty: state.dirty,
    canLeave: () => importing() ? Promise.resolve(false) : state.canLeave(),
    openModel: (key?: string, projectorKey?: string) => importing() ? Promise.resolve(false) : state.openModel(key, projectorKey),
    initialize: state.initialize,
  }
}
