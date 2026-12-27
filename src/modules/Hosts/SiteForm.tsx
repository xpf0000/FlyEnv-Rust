import { reduceMotion, Text, View, type JSX } from "nsh"
import { Switch } from "nsh/base"
import { Glyph, Tip } from "../../components/UI"

// Host/Edit.vue · the same label and trailing switch lanes in both sheets.
export const formGroup = "rounded-lg bg-form-panel"
export const formHeading = "text-[15px] font-semibold text-foreground dark:text-form-line"

export function Setting(p: {
  id: string; label: string; checked: boolean; disabled: boolean
  hint?: string; help?: JSX.Element; regular?: boolean; change(): void
}) {
  return <View class="min-h-8 flex-row items-center justify-between">
    <View class="min-w-0 flex-1 flex-row items-center gap-[5px] mr-5">
      <Text class={p.regular ? "shrink text-base text-foreground dark:text-form-line" : "shrink " + formHeading}>{p.label}</Text>
      <If when={!!p.hint}><View tooltip={<Tip text={p.hint!} fileTool />}><Glyph name="Question" size={12} /></View></If>
      {p.help}
    </View>
    <Switch testID={p.id} accessibilityLabel={p.label} checked={p.checked} onChange={p.change}
      disabled={p.disabled} class="shrink-0 justify-center rounded-full disabled:opacity-50 focus-visible:ring-2 focus-visible:ring-ring"
      trackClass={"h-5 w-10 p-0.5 rounded-full bg-form-switch-off checked:bg-primary hover:opacity-90 active:opacity-75" +
        (reduceMotion() ? "" : " transition-colors")}
      thumbClass={"size-4 rounded-full bg-knob checked:translate-x-5" + (reduceMotion() ? "" : " transition-transform")} />
  </View>
}
