import { hideFloatingActionsWhileEditing } from "../store/FloatingActions"
import { reduceMotion, signal, Text, View, type JSX } from "nsh"
import { Button, Input, Switch } from "nsh/base"
import { button, font, Glyph, Tip } from "./UI"
import { SiteSpinner } from "./SiteTable"
import { t } from "../lang"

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

const line = "h-[42px] min-w-0 text-base placeholder:text-muted-foreground dark:placeholder:text-form-line "
export const control = "rounded border-form-border bg-site-control"
export const controlButton = control + " h-8 border items-center justify-center hover:bg-accent active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-40"
const proxyControl = control + " border px-[11px] focus:border-primary"
const normal = "border-b border-form-line hover:border-b-2 focus:border-b-2 focus:border-success"

export function SiteLine(p: { id: string; value: string; placeholder: string; label?: string; disabled: boolean
  invalid?: boolean; kind?: "path" | "port" | "proxy"; change(value: string): void }) {
  // AppKit's native text layer can lag behind a scrolled row. Keep the idle
  // value and placeholder in the row, with the actual Input in charge of focus, edits and AX.
  const focused = signal(false)
  const proxy = p.kind === "proxy"
  const preview = () => !focused() && !!(p.value || p.placeholder)
  const border = () => proxy ? proxyControl : p.invalid ? "border-b-2 border-form-error" : normal
  const input = proxy ? "h-8 min-w-0 text-sm placeholder:text-muted-foreground " : line
  const color = proxy ? "text-foreground" : "text-foreground dark:text-white"
  return <View class={proxy ? "min-w-0 flex-1" : "min-w-0"}>
    <Input testID={p.id} accessibilityLabel={p.label ?? p.placeholder} value={p.value}
      autoCapitalize="none" autoCorrect={false} readonly={p.disabled} placeholder={preview() ? "" : p.placeholder}
      onFocus={() => focused.set(true)} onBlur={() => focused.set(false)}
      class={input + border() + " " + (preview() ? "text-transparent" : color)} onChange={({value}) => p.change(value)} />
    <If when={preview()}>
      <View importantForAccessibility="no-hide-descendants"
        class={"pointer-events-none absolute inset-0 justify-center" + (proxy ? " px-3" : "")}>
        <Text class={p.value ? (proxy ? font : "text-base text-foreground dark:text-white")
          : (proxy ? "text-sm text-muted-foreground" : "text-base text-muted-foreground dark:text-form-line")}
          style={{numberOfLines:1,textOverflow:"ellipsis"}}>{p.value || p.placeholder}</Text>
      </View>
    </If>
  </View>
}

export function SiteDrawerHeader(p: {
  cancelId: string; saveId: string; title: string; busy: boolean; close(): void; save(): void
}) {
  hideFloatingActionsWhileEditing()
  return <View class="h-[55px] shrink-0 flex-row items-center justify-between bg-form-nav pl-3 pr-5">
    <Button testID={p.cancelId} accessibilityLabel={t("close")} disabled={p.busy} onPress={p.close}
      class="flex-row items-center gap-3 py-[6px] active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
      <View class="size-6 items-center justify-center"><Glyph name="close" size={15} /></View>
      <Text class="text-base text-black dark:text-foreground">{p.title}</Text>
    </Button>
    <Button testID={p.saveId} onPress={p.save} disabled={p.busy}
      class={controlButton+" flex-row gap-1 px-[15px]"}>
      <If when={p.busy}><SiteSpinner size={14} /></If>
      <Text class="text-sm font-medium text-foreground">{t("save")}</Text>
    </Button>
  </View>
}

export function SitePathLine(p: { id: string; chooseId: string; chooseLabel: string
  placeholder: string; value: string; disabled: boolean; invalid?: boolean; compact?: boolean
  change(value: string): void; choose(): void; secondary?: JSX.Element }) {
  return <View class="flex-row items-end">
    <View class="min-w-0 flex-1">
      <SiteLine kind="path" id={p.id} placeholder={p.placeholder} disabled={p.disabled}
        invalid={p.invalid} value={p.value} change={p.change} />
    </View>
    <Button class={button + " size-[18px] " + (p.compact ? "ml-3" : "ml-[30px]")}
      testID={p.chooseId} accessibilityLabel={p.chooseLabel} disabled={p.disabled} onPress={p.choose}>
      <Glyph name="folder" size={18} success />
    </Button>
    {p.secondary}
  </View>
}
