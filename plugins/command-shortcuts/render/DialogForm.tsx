import { cleanup, Image, reduceMotion, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog, Input } from "nsh/base"
import { icon } from "../../../src/components/UI/icons"
import { t } from "../../../src/lang"
import { ShortcutsT as T } from "./lang"
import { CommandShortcutsManager as manager, dialogError, enterForm } from "./manager"

// Element Plus top labels and the reserved space for a blur/submit error.
export function requiredField(initial = "") {
  const value = signal(initial)
  const invalid = signal(false)
  function validate() {
    invalid.set(!value().trim())
    return !invalid()
  }
  return { value, invalid, validate }
}

export function FormField(p: {
  name: "name" | "path" | "description" | "command"
  field: ReturnType<typeof requiredField>
  submit: () => void
  append?: JSX.Element
}) {
  const id = "shortcuts-" + p.name
  const multiline = p.name === "command"
  const first = p.name === "description" || p.name === "name"
  let composing = false
  return <View>
    <View class="flex-row items-center gap-1 h-[22px] mb-2">
      <Text class="text-sm text-error-label">*</Text>
      <Text class="text-sm text-dialog-foreground">{T(p.name)}</Text>
    </View>
    <View class="flex-row">
      <Input testID={id} accessibilityLabel={T(p.name)} autoFocus={first}
        autoCapitalize="none" autoCorrect={false} multiline={multiline}
        submitBehavior={multiline ? "newline" : "submit"}
        value={p.field.value()} onChange={e => p.field.value.set(e.value)}
        onCompositionChange={e => { composing = e.composing }}
        onBlur={() => { composing = false; p.field.validate() }}
        onSubmit={() => { if (!multiline && !composing) p.submit() }}
        class={"flex-1 min-w-0 border text-sm text-dialog-foreground bg-dialog px-[11px] " +
          (p.name === "path" ? "rounded-l " : "rounded ") +
          (multiline ? "font-mono h-[157px] leading-[21px] py-1 " : "h-8 ") +
          (p.field.invalid() ? "border-error-label" : "border-form-border hover:border-disabled focus:border-primary")} />
      {p.append}
    </View>
    <If when={multiline}>
      <Text class="mt-2 text-xs leading-4 text-muted-foreground">{T("unixHint")}</Text>
    </If>
    <View class="h-[18px] pt-0.5">
      <If when={p.field.invalid()}>
        <Text testID={id + "-required"} class="text-xs leading-3 text-error-label">{T("required")}</Text>
      </If>
    </View>
  </View>
}

export function Spinner(p: { primary?: boolean }) {
  return <Image src={icon("Loading")} class={"size-3.5 mr-1.5 " +
    (p.primary ? "tint-primary-foreground" : "tint-disabled") + (reduceMotion() ? "" : " animate-spin")} />
}

const action = "h-8 rounded border px-[15px] flex-row items-center justify-center focus-visible:outline disabled:opacity-50 "

export function DialogForm(p: {
  kind: "folder" | "command"
  title: string
  choosing?: boolean
  onClose(): void
  submit(): void
  children: JSX.Element
}) {
  cleanup(enterForm())
  function close() {
    if (!manager.saving) p.onClose()
  }
  return <Dialog testID={"shortcuts-" + p.kind + "-dialog"} backdropTestID="shortcuts-dialog-backdrop"
    role="dialog" accessibilityLabel={p.title} closeOnBackdropPress={false} closeOnEscape={!manager.saving}
    animation={reduceMotion() ? "none" : "fade"} onOpenChange={e => { if (!e.open) close() }}
    class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg" backdropClass="bg-black/50"
    style={{width: p.kind === "folder" ? 560 : 640, marginTop: windowSize().height * .15}}>
    <If when={!!dialogError()&&!manager.saving}>
      <View class="mb-3 rounded bg-error-alert px-4 py-2 items-center">
        <Text testID="shortcuts-dialog-error" class="text-sm text-error-label">{dialogError()}</Text>
      </View>
    </If>
    <View class="h-[41.5px] flex-row justify-between">
      <Text class="text-lg leading-[25.5px] text-dialog-foreground">{p.title}</Text>
      <Button testID="shortcuts-dialog-close" accessibilityLabel={t("close")} disabled={manager.saving} onPress={close}
        class="size-7 -mr-1.5 -mt-2 items-center justify-center focus-visible:outline">
        <Image src={icon("close")} class="size-3 tint-disabled" />
      </Button>
    </View>
    <Scroll style={{ maxHeight: windowSize().height * .85 - 138 }}>{p.children}</Scroll>
    <View class="flex-row justify-end gap-3 pt-4">
      <Button testID="shortcuts-dialog-cancel" class={action + "border-form-border hover:bg-accent"} disabled={manager.saving} onPress={close}>
        <Text class="text-sm font-medium text-dialog-foreground">{T("cancel")}</Text>
      </Button>
      <Button testID="shortcuts-dialog-save" class={action + "border-primary bg-primary hover:bg-primary-hover"}
        disabled={manager.saving || p.choosing} onPress={p.submit}>
        <If when={manager.saving}><Spinner primary /></If>
        <Text class="text-sm font-medium text-primary-foreground">{T("save")}</Text>
      </Button>
    </View>
  </Dialog>
}
