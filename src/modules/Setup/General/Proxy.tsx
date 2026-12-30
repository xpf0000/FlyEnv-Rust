import { Clipboard, platform, signal, Text, View, type ViewRef } from "nsh"
import { Button, Input } from "nsh/base"
import { HelperTip, HelperTitle } from "../../../components/FlyEnvHelper/Index"
import { briefMessage, messageError, messageSuccess } from "../../../core/Notification"
import { saveSettings, settings } from "../../../store/Preferences"
import { general, SettingsSwitch, update } from "./Fields"
import { quickProxy } from "./ProxyCommand"

function Label(p: { id: string; text: string }) {
  let anchor: ViewRef | undefined
  return <View testID={p.id + "-caption"} class="shrink-0 w-[130px] pr-3">
    <View ref={view => { anchor = view }} testID={p.id + "-label"} accessibilityLabel={p.text}
      class="h-8 justify-center" tooltip={<HelperTip hint="bottom" text={p.text} anchor={() => anchor} />}>
      <Text class="text-sm font-light text-dialog-foreground" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{p.text}</Text>
    </View>
  </View>
}

function Action(p: { id: string; text: string; press(): void; disabled?: boolean }) {
  // Element Plus shares each adjoining border. The button still accepts
  // presses over the entire height of the input, including both edges.
  return <Button testID={p.id} accessibilityLabel={p.text} disabled={p.disabled} onPress={p.press}
    class="group h-8 -my-px -mr-px justify-center px-4 rounded focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-50">
    <Text style={{ letterSpacing: /[\u3400-\u9fff]/.test(p.text) ? 0.24 : 0.12 }}
      class="text-sm font-normal text-message-info group-hover:text-primary">{p.text}</Text>
  </Button>
}

async function copyProxy() {
  try {
    if (await Clipboard.writeText(settings().proxy?.proxy ?? "") === "failed") briefMessage("clipboardError", true)
    else messageSuccess("general.base.copySuccess")
  } catch (error) {
    messageError(error)
  }
}

function ProxyEdit(p: { fast?: boolean }) {
  const id = p.fast ? "settings-fast-proxy" : "settings-proxy"
  const title = () => general(p.fast ? "base.quickSetup" : "base.currentProxy")
  const current = () => (p.fast ? settings().proxy?.fastProxy : settings().proxy?.proxy) ?? ""
  const editing = signal(false)
  const saving = signal(false)
  const draft = signal("")
  function edit() {
    draft.set(current())
    editing.set(true)
  }
  function cancel() {
    editing.set(false)
    draft.set("")
  }
  async function submit() {
    if (saving()) return
    const value = draft().trim()
    saving.set(true)
    try {
      await saveSettings({ proxy: p.fast
        ? { fastProxy: value, proxy: quickProxy(value, platform.os === "windows") }
        : { proxy: value } })
      cancel()
    } catch (error) {
      messageError(error)
    } finally {
      saving.set(false)
    }
  }
  return <View class="flex-row items-center">
    <Label id={id} text={title()} />
    <Input testID={id} accessibilityLabel={title()} readonly={!editing() || saving()}
      autoCapitalize="none" autoCorrect={false} placeholder={p.fast ? "Example: 127.0.0.1:8090" : ""}
      value={editing() ? draft() : current()} onChange={event => { if (editing()) draft.set(event.value) }}
      class="flex-1 min-w-0 h-8 rounded-l border border-form-border hover:border-disabled focus:border-primary bg-onboarding-card px-[10px] text-sm font-light text-dialog-foreground placeholder:text-disabled" />
    <View testID={id + "-actions"} class="flex-row h-8 items-center border-y border-r rounded-r border-form-border bg-dropdown-focus">
      <If when={editing()} else={<>
        <If when={!p.fast}>
          <Action id={id + "-copy"} text={general("common.action.copy")} press={copyProxy} />
        </If>
        <Action id={id + "-edit"} text={p.fast ? title() : general("common.action.edit")} press={edit} />
      </>}>
        <Action id={id + "-cancel"} text={general("base.cancel")} disabled={saving()} press={cancel} />
        <Action id={id + "-confirm"} text={general("base.confirm")} disabled={saving()} press={submit} />
      </If>
    </View>
  </View>
}

export function ProxySettings() {
  return <View>
    <HelperTitle heading={general("base.proxySetting")} />
    <View testID="settings-proxy-panel" class="rounded-lg bg-helper-panel px-5 pt-5 pb-12 gap-[18px]">
      <View class="flex-row items-center">
        <Label id="settings-use-proxy" text={general("base.useProxy")} />
        <SettingsSwitch id="settings-use-proxy" title={general("base.useProxy")} checked={!!settings().proxy?.on}
          change={on => update({ proxy: { on } })} />
      </View>
      <ProxyEdit fast />
      <ProxyEdit />
    </View>
  </View>
}
