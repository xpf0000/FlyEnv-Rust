// FlyEnv c39c72d frpc/render/{ConfigList,Proxies}.vue and style/index.scss .host-edit.
// Native Sheet owns the slide, dimmer, focus and reduced motion. Select owns
// its popup. Validation changes content in place; only a pending action spins.
import { cleanup, Image, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button, Input, Select, Sheet } from "nsh/base"
import { button, Glyph } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { t } from "../../lang"
import arrow from "../../../assets/icons/element-plus/ArrowRight.svg"
import type { Profiles } from "./Controller"
import { formFor, label, payload, remote, types } from "./Form"
import type { ProxyRow } from "./frpc/Wire"
import { tr } from "./lang"

const text = "text-sm text-foreground"
const field = text + " dark:text-white placeholder:text-muted-foreground dark:placeholder:text-form-line border-form-line focus:border-success"
const normal = "h-8 flex-row rounded border border-form-border bg-dialog items-center"

function InputField(p: { id: string; hint: string; value: string; set(value: string): void; numeric?: boolean; multiline?: boolean }) {
  return <Input testID={"frpc-" + p.id} value={p.value} placeholder={p.hint} accessibilityLabel={p.hint}
    autoCorrect={false} autoCapitalize="none" keyboardType={p.numeric ? "numeric" : undefined}
    multiline={p.multiline} onChange={({ value }) => p.set(value)}
    class={field + (p.multiline ? " h-[120px] w-full rounded-lg p-2.5 border focus:border-2" :
      " h-[42px] w-full border-b hover:border-b-2 focus:border-b-2")} />
}

// A native Sheet sits above the window toast layer. Keep failures with
// the form which owns the pending action and its editable values.
function validation() {
  const message = signal("")
  return {
    message,
    reset: () => message.set(""),
    report: (error: unknown) => message.set(error instanceof Error ? error.message : String(error)),
  }
}

function Drawer(p: { error: ReturnType<typeof validation>; title: string; submit: string; busy: boolean; close(): void; save(): void; children: JSX.Element }) {
  return <Sheet open side="right" accessibilityLabel={p.title} closeOnBackdropPress={false}
    onOpenChange={({ open }) => { if (!open) p.close() }}
    popupStyle={{ width: 500 }} popupClass="bg-form-surface" backdropClass="bg-black/50">
    <View class="min-h-0 flex-1">
      <View class="h-[55px] flex-row items-center justify-between bg-form-nav pl-3 pr-5">
        <Button testID="frpc-close" accessibilityLabel={t("close")} onPress={p.close}
          class="group h-9 flex-row items-center gap-3 focus-visible:outline">
          <View class="size-6 items-center justify-center">
            <Image src={icon("close")} class="size-[18px] tint-foreground group-hover:tint-warning" />
          </View>
          <Text class={text}>{p.title}</Text>
        </Button>
        <Button testID="frpc-submit" class={button + " " + normal + " px-[15px]"} disabled={p.busy} onPress={p.save}>
          <If when={p.busy}><Image src={icon("Loading")}
            class={"size-3.5 mr-1 tint-foreground" + (reduceMotion() ? "" : " animate-spin")} /></If>
          <Text class={text}>{p.submit}</Text>
        </Button>
      </View>
      <If when={!!p.error.message()}>
        <View testID="frpc-error" class="mx-3 mt-3 px-3 py-2 flex-row items-center gap-2 rounded bg-card border border-error-label">
          <Text class="flex-1 text-sm text-error-label select-text">{p.error.message()}</Text>
          <Button testID="frpc-error-close" accessibilityLabel={t("close")} class={button + " size-6"} onPress={p.error.reset}>
            <Image src={icon("close")} class="size-4 tint-foreground" />
          </Button>
        </View>
      </If>
      <Scroll class="flex-1 min-h-0">
        <View class="p-3"><View class="rounded-lg bg-form-panel p-5">{p.children}</View></View>
      </Scroll>
    </View>
  </Sheet>
}

type Props = { model: Profiles; close(): void }

export function CreateProfile(p: Props) {
  const name = signal("")
  const note = signal("")
  const error = validation()
  let active = true
  cleanup(() => { active = false })
  async function create() {
    error.reset()
    if (await p.model.create(name().trim(), note().trim(), error.report) && active) p.close()
  }
  return <Drawer error={error} title={tr("newProfile")} submit={tr("create")} busy={p.model.working()} close={p.close} save={() => void create()}>
    <InputField id="profile-name" hint={tr("profileName")} value={name()} set={name.set} />
    <View class="mt-3"><InputField id="profile-note" hint={tr("profileNote")} value={note()} set={note.set} /></View>
  </Drawer>
}

export function ProxyDrawer(p: Props & { profile: string; row?: ProxyRow }) {
  const profile = p.profile
  const editing = p.row?.name ?? ""
  const form = signal(formFor(p.row))
  const update = (patch: Partial<ReturnType<typeof formFor>>) => form.update(value => ({ ...value, ...patch }))
  const type = () => form().type
  const hint = () => tr(type() === "http" ? "httpHint" : type() === "https" ? "httpsHint" : "tcpMuxHint")
  const error = validation()
  let active = true
  cleanup(() => { active = false })
  async function choose(kind: "crt" | "key") {
    const field = kind === "crt" ? "crtPath" : "keyPath"
    error.reset()
    const selected = await p.model.pick(kind, form()[field], error.report)
    if (selected && active && type() === "https") update({ [field]: selected })
  }
  async function save() {
    error.reset()
    if (await p.model.saveProxy(profile, editing, payload(form()), error.report) && active) p.close()
  }
  return <Drawer error={error} title={tr(editing ? "editProxy" : "addProxy")} submit={tr("save")} busy={p.model.working()}
    close={p.close} save={() => void save()}>
    <InputField id="proxy-name" hint={tr("proxyName")} value={form().name} set={name => update({ name })} />
    <View class="mt-3">
      <Select testID="frpc-type" accessibilityLabel={tr("type")} cover={false} offset={12}
        items={types.map(value => ({ value, title: label(value) }))} value={type()}
        onChange={({ value }) => { if (value) update({ type: value }) }}
        popupClass="rounded border border-border bg-popover py-[6px] shadow-md"
        itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
        renderItem={item => <Text testID={"frpc-type-" + item.value}>{item.title}</Text>}
        trigger={<View class={normal + " px-3 justify-between hover:border-primary"}>
          <Text class="text-sm text-dialog-foreground">{label(type())}</Text>
          <Image src={arrow} class="size-3.5 rotate-90 tint-disabled" />
        </View>} />
    </View>
    <View class="mt-3"><InputField id="localIP" hint={tr("localIp")} value={form().localIP} set={localIP => update({ localIP })} /></View>
    <View class="flex-row items-center gap-3 mt-3">
      <View class="flex-1 min-w-0"><InputField id="localPort" numeric hint={tr("localPort")} value={form().localPort}
        set={localPort => update({ localPort })} /></View>
      <If when={remote(type())}>
        <View class="flex-1 min-w-0"><InputField id="remotePort" numeric hint={tr("remotePort")} value={form().remotePort}
          set={remotePort => update({ remotePort })} /></View>
      </If>
    </View>
    <If when={!remote(type())}>
      <Text class="text-xs leading-4 text-foreground opacity-60 mt-2">{hint()}</Text>
      <View class="mt-10"><InputField id="domains" multiline hint={tr("domainNames")}
        value={form().domains} set={domains => update({ domains })} /></View>
    </If>
    <If when={type() === "https"}>
      <Each of={["crtPath", "keyPath"] as const} key={field => field}>
        {field => <View class="flex-row items-end mt-3">
          <View class="flex-1 min-w-0">
            <InputField id={field()} hint={tr(field() === "crtPath" ? "certPath" : "keyPath")} value={form()[field()]}
              set={value => update({ [field()]: value })} />
          </View>
          <Button class={button + " ml-[30px] size-[18px]"} testID={"frpc-choose-" + field()}
            disabled={p.model.picking()} accessibilityLabel={tr(field() === "crtPath" ? "chooseCert" : "chooseKey")}
            onPress={() => void choose(field() === "crtPath" ? "crt" : "key")}>
            <Glyph name="folder" success size={18} />
          </Button>
        </View>}
      </Each>
    </If>
  </Drawer>
}
