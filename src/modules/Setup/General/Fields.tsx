import { computed, OffscreenCanvas, reduceMotion, signal, View, windowSize, type JSX } from "nsh"
import { Switch } from "nsh/base"
import { ChoiceField } from "../../../components/UI"
import { HelperTitle } from "../../../components/FlyEnvHelper/Index"
import { fail } from "../../../core/Notification"
import { t } from "../../../lang"
import { saveSettings } from "../../../store/Preferences"
import type { AppPreferencePatch } from "../../../bridge"
import "./Messages"

export const general = (key: string) => t("general." + key)
export const update = (patch: AppPreferencePatch) => void saveSettings(patch).catch(fail)
export const row = "flex-row items-start gap-[30px]"
export const half = "flex-1 min-w-0"
export const panel = "rounded-lg bg-helper-panel flex-row items-center py-[30px] px-5"

export function SettingsCard(p: { id: string; title: string; tip?: string; helpId?: string; buttons?: JSX.Element; children?: JSX.Element }) {
  return <View class={half}>
    <HelperTitle popover heading={p.title} tip={p.tip} tipId={p.helpId}>{p.buttons}</HelperTitle>
    <View testID={p.id + "-panel"} class={panel}>{p.children}</View>
  </View>
}

export interface Toggle {
  checked: boolean
  disabled?: boolean
  change(value: boolean): void
}

export function SettingsSwitch(p: Toggle & { id: string; title: string }) {
  return <View class="h-8 justify-center">
    <Switch testID={p.id} accessibilityLabel={p.title} checked={p.checked} disabled={p.disabled}
      onChange={event => p.change(event.checked)}
      class="shrink-0 justify-center rounded-full focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50"
      trackClass={"h-5 w-10 p-0.5 rounded-full bg-site-switch checked:bg-primary" +
        (reduceMotion() ? "" : " transition-colors")}
      thumbClass={"size-4 rounded-full bg-knob checked:translate-x-5" +
        (reduceMotion() ? "" : " transition-transform")} />
  </View>
}

export function ToggleCard(p: Toggle & { id: string; title: string; tip?: string; helpId?: string }) {
  return <SettingsCard id={p.id} title={p.title} tip={p.tip} helpId={p.helpId}>
    <SettingsSwitch id={p.id} title={p.title} checked={p.checked} disabled={p.disabled} change={p.change} />
  </SettingsCard>
}

export function SettingsSelect(p: {
  id: string; title: string; value: string; choices: { value: string; title: string }[]
  placeholder?: string; disabled?: boolean; change(value: string): void
}) {
  // el-select keeps its trigger width, then grows the list to the widest
  // single-line option. Each row has 20 pt on either side and the popup a border.
  const context = new OffscreenCanvas(1, 1).getContext("2d")
  context.font = "14px system-ui"
  const letterSpacing = 0.2
  const trigger = signal(0)
  const content = computed(() => p.choices.reduce((max, { title }) =>
    Math.max(max, Math.ceil(context.measureText(title).width + [...title].length * letterSpacing) + 42), 0))
  const width = () => Math.min(windowSize().width - 32, Math.max(trigger(), content()))
  return <View class={half} onLayout={({ bounds }) => trigger.set(bounds.size.width)}>
    <ChoiceField id={p.id} dropdown fill disabled={p.disabled} value={p.value} items={p.choices}
      label={p.title} placeholder={p.placeholder} onChange={p.change} menuSize={{ width: width(), maxListHeight: 274, letterSpacing }}
      textClass="text-sm font-light text-dialog-foreground" triggerClass={"rounded border-form-border " + (p.disabled ? "bg-dropdown-focus" : "bg-onboarding-card hover:border-disabled")} />
  </View>
}
