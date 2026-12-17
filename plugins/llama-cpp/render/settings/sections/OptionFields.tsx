// FlyEnv c39c72d plugins/llamacpp/render/settings/sections/OptionFields.vue.
import { View, type JSX } from "nsh"
import { locale } from "../../../../../src/lang"
import { LlamaCppT as T } from "../../lang"
import { getSetting, setSetting, settingFields, type SettingField, type RuntimeCapabilities, type DeviceInfo } from "../../../shared/launchOptions"
import { canonicalOption, parseExtraArgs, tokenizeExtraArgs, type ParsedOption } from "../../../shared/extraArguments"
import type { Settings } from "../Controller"
import { FormGrid, FormItem, Hint, SettingButton, SettingInput, SettingNumber, SettingSelect, actionsClass } from "../Form"

const defaultValue = "__runtime_default__"
const custom = "__custom_layers__"

export function parsedExtras(source: string, caps?: RuntimeCapabilities): ParsedOption[] {
  if (!caps) return []
  try { return parseExtraArgs(tokenizeExtraArgs(source), caps) }
  catch { return [] }
}
export function withoutOption(source: string, option: ParsedOption) {
  return source.slice(0, option.start ?? 0) + source.slice(option.end ?? 0)
}

export function DeviceField(p: {
  label: string; value?: string; devices?: DeviceInfo[]; disabled?: boolean
  multiple?: boolean; change(value: string | undefined): void
}) {
  const detected = () => p.devices ?? []
  return <View class="w-full flex-row items-center gap-2">
    <View class="flex-1 min-w-0">
      <SettingInput label={p.label} value={p.value ?? ""} disabled={p.disabled}
        placeholder={T("defaultValue")} change={value => p.change(value || undefined)} />
    </View>
    <If when={detected().length > 0}>
      <View class="w-[135px] min-w-0">
        <SettingSelect label={p.label} value={p.multiple ? undefined : p.value}
          placeholder={p.label} disabled={p.disabled} searchable
          items={detected().map(device => ({ value: device.name, title: device.name + " · " + device.description }))}
          change={value => p.change(!p.multiple ? value : Array.from(new Set([
            ...(p.value?.split(",").filter(Boolean) ?? []), value,
          ])).join(","))} />
      </View>
    </If>
  </View>
}

export function OptionFields(p: {
  state: Settings; group: SettingField["group"]; caps?: RuntimeCapabilities
  devices?: DeviceInfo[]; children?: (width: number) => JSX.Element
}) {
  const state = p.state
  const fields = settingFields.filter(field => field.group === p.group)
  const extra = () => parsedExtras(state.profile.value()?.extraArgsText ?? "", p.caps)
  function Row(row: { field: SettingField; width: number }) {
    const field = row.field
    const name = () => locale() === "zh-CN" ? field.zh : field.en
    const id = "llama-settings-option-" + field.path.replaceAll(".", "-")
    const read = () => getSetting(state.profile.value(), field.path, state.backend())
    const cap = () => p.caps?.byAlias[field.flag]
    const extraOption = () => extra().find(option => option.canonicalName ===
      canonicalOption(cap()?.canonicalName ?? field.flag.slice(2)))
    const unsupported = () => !!p.caps && !cap() && !(field.negative && p.caps.byAlias[field.negative])
      && !(field.path === "performance.loadMode" && (p.caps.byAlias["--mmap"] || p.caps.byAlias["--mlock"]))
    const disabled = () => state.busy() || unsupported() || !!extraOption() ||
      (field.path.startsWith("backend.") && state.backend() === "cpu")
    const layerChoices = () => [0, ...((field.values ?? []).filter(value => cap()?.helpLine?.includes(value)))]
    const choices = (): (string | boolean)[] => field.type === "boolean" ? [true, false] :
      (cap()?.values ?? (field.path === "performance.loadMode" && !cap()
        ? ["mmap", "mlock", "mmap+mlock"] : field.values ?? []))

    const write = (input: unknown) => {
      let value = input === defaultValue || input === "" || input === null ? undefined : input
      if (field.type === "layers" && typeof value === "string" && /^\d+$/.test(value)) value = Number(value)
      if (field.type === "ratios" && value !== undefined) value = String(value).split(",").map(Number)
      state.profile.change(profile => setSetting(profile, field.path, state.backend(), value))
    }
    const move = () => {
      const option = extraOption()
      if (!option) return
      state.profile.change(profile => {
        profile.extraArgsText = withoutOption(profile.extraArgsText, option)
        const original = option.values[0]
        const value = field.type === "boolean" ? !option.negative :
          field.type === "number" || field.type === "layers" && /^\d+$/.test(original) ? Number(original) :
          field.type === "ratios" ? original.split(",").map(Number) : original
        setSetting(profile, field.path, state.backend(), value)
      })
    }
    const fieldTitle = () => name() + " · " + field.flag
    const control = () => {
      if (field.path.endsWith("Device")) {
        return <DeviceField label={name()} value={read()} devices={p.devices} disabled={disabled()}
          multiple={field.path === "backend.gpuDevice"} change={write} />
      }
      if (field.type === "layers") {
        return <View class="w-full flex-row items-center gap-2">
          <View class="min-w-0 flex-1">
            <SettingNumber id={id} label={fieldTitle()} value={typeof read() === "number" ? read() : undefined}
              min={field.min} max={field.max} controlsRight disabled={disabled()} placeholder={T("customLayers")} change={write} />
          </View>
          <View class="w-[140px] min-w-[110px] max-w-[45%]">
            <SettingSelect id={id + "-mode"} label={T("customLayers")} disabled={disabled()}
              value={read() === undefined ? defaultValue : typeof read() === "number" ? custom : read()}
              items={[
                { value: defaultValue, title: T("defaultValue") },
                ...layerChoices().filter(value => typeof value === "string").map(value => ({ value: String(value), title: String(value) })),
                { value: custom, title: T("customLayers"), disabled: true },
              ]} change={value => { if (value !== custom) write(value) }} />
          </View>
        </View>
      }
      if (field.type === "enum" || field.type === "boolean") {
        return <SettingSelect id={id} label={fieldTitle()} disabled={disabled()} searchable
          value={read() === undefined ? defaultValue : String(read())} items={[
            { value: defaultValue, title: T("defaultValue") },
            ...choices().map(value => ({
              value: String(value),
              title: typeof value === "boolean" ? T(value ? "enabledValue" : "disabledValue") : value,
            })),
          ]} change={value => write(field.type === "boolean" && value !== defaultValue ? value === "true" : value)} />
      }
      if (field.type === "number") {
        return <SettingNumber id={id} label={fieldTitle()} value={read()}
          min={field.min} max={field.max} integer={field.integer ?? false}
          disabled={disabled()} placeholder={T("defaultValue")} change={write} />
      }
      return <SettingInput id={id} label={fieldTitle()} disabled={disabled()}
        value={field.type === "ratios" ? read()?.join(",") ?? "" : read() ?? ""}
        placeholder={T("defaultValue")} change={write} />
    }

    return <FormItem title={name()} width={field.path === "base.alias" ? undefined : row.width}
      side={<If when={read() !== undefined}><SettingButton kind="warning" label={T("defaultValue")}
        disabled={state.busy()} press={() => write(undefined)} /></If>}>
      {control()}
      <If when={!!extraOption()} else={<If when={unsupported()}><Hint text={T("capabilityUnknown")} /></If>}>
        <View class={actionsClass}>
          <Hint text={T("sourceExtra")} />
          <SettingButton kind="link" label={T("moveToForm")} disabled={state.busy()} press={move} />
        </View>
      </If>
    </FormItem>
  }
  return <FormGrid>{width => <>
    {fields.map(field => <Row field={field} width={width} />)}
    {p.children?.(width)}
  </>}</FormGrid>
}
