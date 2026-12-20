import { Image, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button, Checkbox, Input, Select } from "nsh/base"
import icon from "../../../assets/icons/tools/qr-code-generator.svg"
import Show from "../../../assets/icons/element-plus/View.svg"
import Hide from "../../../assets/icons/element-plus/Hide.svg"
import { button, font } from "../../components/UI"
import { t } from "../../lang"
import type { ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import { createQrControls } from "./QRCodeGenerator"
import { eapMethods, phaseMethods, wifiPayload } from "./WifiPayload"

const encryptions = [
  { title: "No password", value: "nopass" }, { title: "WPA/WPA2", value: "WPA" },
  { title: "WEP", value: "WEP" }, { title: "WPA2-EAP", value: "WPA2-EAP" },
]
const methods = eapMethods.map(value => ({ title: value, value }))
const phases = phaseMethods.map(value => ({ title: value, value }))
const frame = "h-8 min-w-0 flex-1 rounded border border-input bg-card focus:border-primary"

function Field(p: { label: string; children: JSX.Element }) {
  return <View class="mb-[18px] shrink-0 gap-2">
    <View class="h-[22px] justify-center"><Text class={font}>{p.label}</Text></View>
    <View class="h-8 flex-row items-center">{p.children}</View>
  </View>
}

type Control<T> = { id: string; label: string; value: T; change(value: T): void }

function Choice(p: Control<string> & { items: typeof encryptions; searchable?: boolean }) {
  return <Field label={p.label}>
    <Select testID={p.id} accessibilityLabel={p.label} items={p.items} value={p.value || null}
      searchable={p.searchable} searchTestID={p.id + "-search"} searchAccessibilityLabel={p.label}
      searchPlaceholder={tr("wifiSelect")} cover={false} onChange={({ value }) => { if (value) p.change(value) }}
      class={frame + " px-3 focus-visible:outline"}
      popupClass="rounded border border-input bg-dialog py-1 shadow-md"
      searchClass="h-8 border-b border-input px-3 text-sm text-foreground"
      itemClass="h-[34px] justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
      empty={<Text class="px-3 py-2 text-sm text-muted-foreground">{t("noData")}</Text>}
      trigger={() => <View class="flex-1 flex-row items-center justify-between">
        <Text class={p.value ? font : "text-sm text-muted-foreground"}>
          {p.items.find(item => item.value === p.value)?.title ?? tr("wifiSelect")}
        </Text>
        <View class="mb-1 size-[7px] rotate-45 border-b border-r border-muted-foreground" />
      </View>} />
  </Field>
}

function Entry(p: Control<string> & { placeholder: string; secret?: boolean }) {
  const revealed = signal(false)
  return <Field label={p.label}>
    <Input testID={p.id} accessibilityLabel={p.label} placeholder={p.placeholder} value={p.value}
      autoCapitalize="none" autoCorrect={false} autoComplete="off" masked={p.secret && !revealed()}
      class={frame + " px-3 text-sm text-foreground" + (p.secret ? " pr-9" : "")}
      onChange={({ value }) => { p.change(value); if (!value) revealed.set(false) }} />
    <If when={p.secret && !!p.value}>
      <Button testID="wifi-reveal" accessibilityLabel={tr(revealed() ? "wifiHide" : "wifiShow")}
        class={button + " absolute right-1 size-8"} onPress={() => revealed.set(!revealed())}>
        <Image src={revealed() ? Show : Hide} class="size-3.5 tint-muted-foreground" />
      </Button>
    </If>
  </Field>
}

function Flag(p: Control<boolean>) {
  return <Field label={p.label}>
    <Checkbox testID={p.id} accessibilityLabel={p.label} checked={p.value}
      onChange={({ checked }) => p.change(checked === true)} class="h-8 justify-center focus-visible:outline"
      indicatorClass="size-3.5 rounded-sm border border-input items-center justify-center checked:bg-primary checked:border-primary"
      indicator={<Text class="text-xs text-primary-foreground">{p.value ? "✓" : ""}</Text>} />
  </Field>
}

export function createWifiQrTool(client: ToolClient) {
  const label = () => tr("wifiQrTitle")
  function Page() {
    const encryption = signal("WPA")
    const ssid = signal("")
    const hidden = signal(false)
    const password = signal("")
    const method = signal("")
    const identity = signal("")
    const anonymous = signal(false)
    const phase = signal("")
    const { Colors, Result, visible } = createQrControls(client, () => wifiPayload({
      encryption: encryption(), ssid: ssid(), hidden: hidden(), password: password(),
      method: method(), identity: identity(), anonymous: anonymous(), phase: phase(),
    }), () => "medium", label)

    return <View class="min-h-0 flex-1 p-3 pb-0">
      <Scroll testID="wifi-scroll" class="min-h-0 flex-1">
        <View testID="wifi-card" class="shrink-0 rounded border border-border bg-card p-5 shadow-sm">
          <Choice id="wifi-encryption" label="Encryption Method" items={encryptions} value={encryption()} change={encryption.set} />
          <Entry id="wifi-ssid" label="SSID:" placeholder="Your WiFi SSID..." value={ssid()} change={ssid.set} />
          <Flag id="wifi-hidden" label="Hidden SSID" value={hidden()} change={hidden.set} />
          <If when={encryption() !== "nopass"}>
            <Entry id="wifi-password" label="Password:" placeholder="Your WiFi Password..." secret value={password()} change={password.set} />
          </If>
          <If when={encryption() === "WPA2-EAP"}>
            <Choice id="wifi-method" label="EAP method:" searchable items={methods} value={method()} change={method.set} />
            <Entry id="wifi-identity" label="Identity:" placeholder="Your EAP Identity..." value={identity()} change={identity.set} />
            <Flag id="wifi-anonymous" label="Anonymous?" value={anonymous()} change={anonymous.set} />
            <Choice id="wifi-phase" label="EAP Phase 2 method" searchable items={phases} value={phase()} change={phase.set} />
          </If>
          <Colors />
          <If when={visible()}><Result /></If>
        </View>
      </Scroll>
    </View>
  }
  return { id: "wifi-qr-code-generator", category: "images", icon, label, page: () => <Page /> }
}
