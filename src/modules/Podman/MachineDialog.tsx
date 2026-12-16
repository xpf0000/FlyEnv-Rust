import { Image, reduceMotion, Scroll, Text, View, windowSize, type JSX } from "nsh"
import { Button, Dialog, Input, NumberInput } from "nsh/base"
import { button, Toggle } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { primary, secondary } from "../../components/AiGateway/Controls"
import { label } from "./lang"
import { ranges, rosettaTooOld, type State } from "./State"

function Field(p: { title: string; required?: boolean; children: JSX.Element }) {
  return <View class="mb-[18px]">
    <View class="h-[22px] mb-2 flex-row items-center">
      <If when={p.required}><Text class="text-sm text-red-500 mr-1">*</Text></If>
      <Text class="text-sm text-dialog-foreground">{label(p.title)}</Text>
    </View>
    <View class="min-h-8 justify-center">{p.children}</View>
  </View>
}

function Resource(p: { state: State; field: keyof typeof ranges; title: string; unit?: string }) {
  const state = p.state
  const key = p.field
  const [min, max] = ranges[key]
  const control = "w-8 h-[30px] bg-muted border-form-border justify-center items-center disabled:opacity-40 hover:bg-accent"
  return <Field title={p.title}>
    <View class="flex-row items-center">
      <NumberInput testID={"podman-form-" + key} accessibilityLabel={label(p.title)}
        min={min} max={max} value={state.form()[key] || null} disabled={state.inspecting() || state.submitting()}
        onChange={e => state.form.update(old => ({ ...old, [key]: e.value ?? 0 }))}
        class="flex-row items-center w-[150px] h-8 overflow-hidden rounded border border-form-border hover:border-disabled focus-within:border-primary"
        inputClass="h-[30px] flex-1 min-w-0 text-center text-sm text-dialog-foreground"
        decrementButtonClass={control + " border-r"} incrementButtonClass={control + " border-l"}
        decrementButton={<Text class="text-sm text-dialog-foreground">−</Text>}
        incrementButton={<Text class="text-sm text-dialog-foreground">+</Text>} />
      <If when={p.unit}><Text class="ml-2 text-xs text-dialog-foreground">{p.unit}</Text></If>
    </View>
  </Field>
}

function Option(p: { state: State; field: "isDefault" | "rootful" | "rosetta" }) {
  const state = p.state
  const key = p.field
  const title = "podman." + key
  const oldVersion = () => key === "rosetta" && rosettaTooOld(state.data()?.version ?? "")
  return <Field title={title}>
    <View class="items-start gap-1">
      <View class="h-8 justify-center">
        <Toggle id={"podman-form-" + key} label={label(title)} preference
          disabled={state.inspecting() || state.submitting() || oldVersion()}
          checked={state.form()[key] && !oldVersion()}
          onChange={() => state.form.update(old => ({ ...old, [key]: !old[key] }))} />
      </View>
      <If when={key === "rosetta"}>
        <Text class="text-xs text-muted-foreground">{label(oldVersion() ? "podman.rosettaNeedVersion" : "podman.rosettaGlobalTip")}</Text>
      </If>
    </View>
  </Field>
}

export function MachineDialog(p: { state: State }) {
  const state = p.state
  const add = () => state.editor() === "add"
  const title = () => add() ? label("podman.Machine") + label("common.action.add")
    : label("common.action.edit") + label("podman.Machine")
  const input = "h-8 text-sm text-dialog-foreground rounded border border-form-border hover:border-disabled focus:border-primary px-[10px]"
  return <Dialog testID="podman-machine-dialog" accessibilityLabel={title()} role="dialog"
    animation={reduceMotion() ? "none" : "fade"} closeOnEscape={!state.submitting()} closeOnBackdropPress={!state.submitting()}
    onOpenChange={e => { if (!e.open) state.close() }} backdropClass="bg-black/50"
    class="mx-auto mb-auto rounded bg-onboarding-card dark:bg-[#1d2033] p-4 shadow-lg"
    style={{ width: 600, height: windowSize().height * 0.75, marginTop: windowSize().height * 0.15 }}>
    <View class="h-[41.5px] shrink-0 flex-row justify-between">
      <Text class="flex-1 text-lg text-foreground">{title()}</Text>
      <Button testID="podman-form-close" accessibilityLabel={label("common.action.close")} class={button + " -mr-1 -mt-2 size-7"}
        disabled={state.submitting()} onPress={state.close}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
    </View>
    <If when={!!state.validation()}>
      <Text testID="podman-form-error" class="shrink-0 text-sm text-destructive px-2 pb-2">{state.validation()}</Text>
    </If>
    <Scroll testID="podman-machine-fields" class="flex-1 min-h-0">
      <View class="pt-2 px-2">
        <If when={add()}>
          <Field title="common.label.name" required>
            <Input testID="podman-form-name" accessibilityLabel={label("common.label.name")} class={input}
              value={state.form().name} maxLength={32} autoCapitalize="none" autoCorrect={false} readonly={state.submitting()}
              onChange={e => state.form.update(old => ({ ...old, name: e.value }))} />
          </Field>
        </If>
        <Resource state={state} field="cpus" title="podman.CPU" />
        <Resource state={state} field="memory" title="podman.Memory" unit="MB" />
        <If when={add()}>
          <Resource state={state} field="disk" title="podman.DiskSize" unit="GiB" />
          <Option state={state} field="isDefault" />
        </If>
        <Option state={state} field="rootful" />
        <If when={add() && state.data()?.arm}><Option state={state} field="rosetta" /></If>
        <If when={add()}>
          <Field title="podman.remoteUsername">
            <Input testID="podman-form-remoteUsername" accessibilityLabel={label("podman.remoteUsername")} class={input}
              value={state.form().remoteUsername} placeholder="user" autoCapitalize="none" autoCorrect={false}
              readonly={state.submitting()} onChange={e => state.form.update(old => ({ ...old, remoteUsername: e.value }))} />
          </Field>
        </If>
      </View>
    </Scroll>
    <View class="shrink-0 mt-4 flex-row justify-end gap-3">
      <Button testID="podman-form-confirm" class={primary + " flex-row"} disabled={state.submitting() || state.inspecting()}
        onPress={() => void state.submit()}>
        <If when={state.submitting()}><Image src={icon("Loading")} class={"mr-1 size-3.5 tint-primary-foreground" +
          (reduceMotion() ? "" : " animate-spin")} /></If>
        <Text class="text-sm text-primary-foreground">{label("base.confirm")}</Text>
      </Button>
      <Button testID="podman-form-cancel" class={secondary} disabled={state.submitting()} onPress={state.close}>
        <Text class="text-sm text-dialog-foreground">{label("base.cancel")}</Text>
      </Button>
    </View>
  </Dialog>
}
