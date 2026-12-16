import { Image, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button, Input, NumberInput } from "nsh/base"
import arrow from "../../../assets/icons/element-plus/ArrowRight.svg"
import { header, primary, secondary } from "../../components/AiGateway/Controls"
import { button, Check, confirm, font, panel, Toggle } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { label } from "./lang"
import type { State } from "./State"

const input = "h-8 border border-form-border bg-card px-[10px] text-sm text-dialog-foreground hover:border-disabled focus:border-primary disabled:bg-muted disabled:text-disabled"
const step = "w-8 h-[15px] bg-muted border-form-border items-center justify-center disabled:opacity-40 hover:bg-accent"

function Field(p: { title: string; children: JSX.Element }) {
  return <View class="mb-[18px]">
    <View class="h-[22px] mb-2 justify-center"><Text class="text-sm text-dialog-foreground">{label(p.title)}</Text></View>
    {p.children}
  </View>
}

function Origins(p: { state: State }) {
  const s = p.state
  const draft = signal("")
  const origins = () => s.config()?.allowedOrigins ?? []
  const disabled = () => s.loading() || !!s.saving() || !s.config()
  let composing = false
  function remove(index: number) {
    if (!disabled() && index >= 0) void s.save({ allowedOrigins: origins().filter((_, i) => i !== index) })
  }
  function add(text: string) {
    const next = text.trim()
    if (composing || disabled() || !next) return
    draft.set("")
    if (!origins().includes(next)) void s.save({ allowedOrigins: [...origins(), next] })
  }
  return <Field title="allowedBrowserOrigins">
    <View class="min-h-8 flex-row flex-wrap items-center gap-1 px-[10px] py-[3px] rounded border border-form-border focus-within:border-primary">
      <Each of={origins()} key={value => value}>{value =>
        <View class="h-6 flex-row items-center gap-1 rounded bg-muted px-2 max-w-full">
          <Text class="text-xs text-dialog-foreground min-w-0 shrink" style={{ numberOfLines: 1 }}>{value()}</Text>
          <Button testID={"mcp-remove-" + origins().indexOf(value())} accessibilityLabel={"× " + value()}
            class={button + " size-4"} disabled={disabled()} onPress={() => remove(origins().indexOf(value()))}>
            <Text class="text-sm text-muted-foreground">×</Text>
          </Button>
        </View>
      }</Each>
      <Input testID="mcp-origin" class="flex-1 min-w-12 h-6 text-sm text-dialog-foreground placeholder:text-disabled"
        accessibilityLabel={label("allowedBrowserOrigins")} value={draft()} disabled={disabled()}
        placeholder={origins().length ? "" : "http://127.0.0.1:9931"} submitBehavior="submit"
        onCompositionChange={e => { composing = e.composing }} onChange={e => draft.set(e.value)}
        onKeyPress={e => { if (!composing && e.key === "Backspace" && !draft()) remove(origins().length - 1) }}
        onSubmit={e => add(e.text)} />
    </View>
    <Text class="mt-1 text-xs leading-4 text-gray-500">{label("allowedBrowserOriginsTip")}</Text>
  </Field>
}

function Preference(p: { state: State; field: "autoStart" | "independentService" }) {
  const s = p.state
  const key = p.field
  function change() {
    const cfg = s.config()
    if (!cfg) return
    void s.save({
      autoStart: key === "autoStart" ? !cfg.autoStart : cfg.autoStart,
      independentService: key === "independentService" ? !cfg.independentService : cfg.independentService,
    })
  }
  return <View class="flex-row items-center justify-between gap-4 mb-[18px]">
    <View class="gap-1 flex-1 min-w-0">
      <View class="h-8 justify-center"><Text class={font}>{label(key)}</Text></View>
      <Text class="text-xs leading-4 text-gray-500">{label(key + "Tip")}</Text>
    </View>
    <Toggle preference id={"mcp-" + key} label={label(key)} checked={!!s.config()?.[key]}
      disabled={!s.config() || !!s.saving()} onChange={change} />
  </View>
}

export function Service(p: { state: State }) {
  const s = p.state
  const host = signal<string | undefined>(undefined)
  const port = signal<number | null | undefined>(undefined)
  let editingPort = false
  const busy = () => s.loading() || s.starting() || !s.config()
  const locked = () => busy() || s.running() || s.offline()
  function saveAddress(remote?: boolean) {
    const cfg = s.config()
    if (!cfg || locked()) return
    const next = { host: host() ?? cfg.host, port: port() ?? cfg.port, allowRemote: remote ?? cfg.allowRemote }
    if (next.host === cfg.host && next.port === cfg.port && next.allowRemote === cfg.allowRemote) {
      host.set(undefined)
      port.set(undefined)
      return
    }
    const prevHost = host(), prevPort = port()
    void s.save(next).then(() => {
      if (host() === prevHost) host.set(undefined)
      if (port() === prevPort) port.set(undefined)
    })
  }
  async function allowRemote(value: boolean) {
    if (!value || await confirm(label("allowRemote"), label("allowRemoteWarning"))) saveAddress(value)
  }
  return <View class={panel + " shadow-md"}>
    <View class={header}>
      <View class="flex-row items-center gap-3">
        <Text class={font}>{label("title")}</Text>
        <View class={"h-6 px-2.5 justify-center rounded-full border " +
          (s.running() ? "bg-success/10 border-success/20" : "bg-muted border-disabled/20")}>
          <Text class={s.running() ? "text-xs text-success" : "text-xs text-disabled"}>
            {label(s.running() ? "state.running" : "stopped")}
          </Text>
        </View>
      </View>
      <Button testID="mcp-control" class={(s.running() ? button + " h-8 px-[15px] rounded bg-destructive" : primary) + " flex-row"}
        disabled={busy()} onPress={() => void s.control(!s.running())}>
        <If when={s.starting()}><Image src={icon("Loading")} class={"size-3.5 mr-1 tint-primary-foreground" + (reduceMotion() ? "" : " animate-spin")} /></If>
        <Text class="text-sm text-primary-foreground">{label(s.running() ? "action.stop" : "action.start")}</Text>
      </Button>
    </View>
    <Scroll class="flex-1 min-h-0">
      <View class="p-5">
        <Text class="text-sm text-gray-500 mb-5 leading-5">{label("description")}</Text>
        <Field title="host">
          <Input testID="mcp-host" accessibilityLabel={label("host")} class={input + " rounded"}
            value={host() ?? s.config()?.host ?? ""} disabled={locked()}
            onChange={e => host.set(e.value)} onBlur={() => saveAddress()} />
        </Field>
        <Field title="label.port">
          <NumberInput testID="mcp-port" accessibilityLabel={label("label.port")} controlsRight min={1024} max={65535}
            value={port() === undefined ? s.config()?.port : port()} disabled={locked()}
            onFocus={() => { editingPort = true }} onBlur={() => { editingPort = false; saveAddress() }}
            onSubmit={e => { port.set(e.value); saveAddress() }}
            onChange={e => { port.set(e.value); if (!editingPort) saveAddress() }}
            class="w-[150px] h-8 flex-row items-center rounded overflow-hidden border border-form-border focus-within:border-primary disabled:bg-muted"
            inputClass="h-[30px] flex-1 min-w-0 text-center text-sm text-dialog-foreground disabled:text-disabled"
            controlsClass="border-l border-form-border" incrementButtonClass={step + " border-b"} decrementButtonClass={step}
            incrementButton={<Image src={arrow} class="size-3 -rotate-90 tint-dialog-foreground" />}
            decrementButton={<Image src={arrow} class="size-3 rotate-90 tint-dialog-foreground" />} />
        </Field>
        <Field title="token">
          <View class="flex-row">
            <Input testID="mcp-token" readonly accessibilityLabel={label("token")} value={s.config()?.token ?? ""}
              class={input + " rounded-l flex-1 min-w-0"} />
            <Button testID="mcp-regenerate" class={secondary + " rounded-l-none border-l-0 bg-muted px-5"}
              disabled={!s.config() || !!s.saving()} onPress={() => void s.save({ regenerate: true })}>
              <Text class="text-sm text-disabled">{label("regenerateToken")}</Text>
            </Button>
          </View>
        </Field>
        <Origins state={s} />
        <Preference state={s} field="autoStart" />
        <Preference state={s} field="independentService" />
        <View class="mb-[18px]">
          <View class="h-8 flex-row items-center">
            <Check compact label={label("allowRemote")} checked={!!s.config()?.allowRemote} disabled={locked() || !!s.saving()} onChange={allowRemote} />
          </View>
          <Text class="text-xs leading-4 text-orange-500 mt-2">{label("allowRemoteTip")}</Text>
        </View>
      </View>
    </Scroll>
  </View>
}
