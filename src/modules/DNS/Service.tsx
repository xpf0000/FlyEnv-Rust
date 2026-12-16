import { cleanup, colorScheme, Image, List, reduceMotion, signal, Text, untracked, View, windowSize } from "nsh"
import { Button, Tooltip } from "nsh/base"
import { button, ChoiceField, Glyph, panel, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { registerMessages, t } from "../../lang"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"
import type { Action, LogEntry, Status } from "./Wire"

registerMessages("dns", {
  empty: ["No Data", "暂无数据"],
  history: ["DNS answers", "DNS 应答记录"],
  help: ["Using the DNS server", "使用 DNS 服务器"],
  info: [
    "The DNS server resolves local site names and entries in /etc/hosts so other devices on your LAN can access them.\n" +
    "1. Start the DNS server.\n" +
    "2. On the other computer or phone, note its current DNS settings and set the DNS server to {ip}. Restore the original settings when finished.\n" +
    "3. Test a site name with dig @{ip} domain or nslookup domain {ip}.\n" +
    "4. Open the site by its domain name on the other device.",
    "DNS 服务器会解析本机站点和 /etc/hosts 中的域名，供局域网内的其他电脑或手机访问。\n" +
    "1. 启动 DNS 服务器。\n" +
    "2. 记下其他设备的原 DNS 设置，将 DNS 服务器设为 {ip}。使用结束后恢复原设置。\n" +
    "3. 使用 dig @{ip} 域名 或 nslookup 域名 {ip} 测试解析。\n" +
    "4. 在其他设备上用域名访问本机站点。",
  ],
})

interface Props {
  status?: Status
  busy: boolean
  observe(): () => void
  control(action: Action): void
  rows: LogEntry[]
  clearing: boolean
  clear(): void
}

function Address(p: { status?: Status }) {
  const selection = signal("")
  const addresses = () => p.status?.addresses ?? []
  const fixed = () => p.status?.bind && p.status.bind !== "0.0.0.0" ? p.status.bind : ""
  const ip = () => fixed() || (addresses().includes(selection()) ? selection() : addresses()[0] ?? "")
  const text = () => "text-[26px] leading-[45.5px] " + (p.status?.running ? "text-success" : "text-foreground")
  return <View class="mt-6 flex-row h-[45.5px] shrink-0 items-center justify-center gap-5">
    <Text class={text()}>DNS IP:</Text>
    <If when={!fixed() && addresses().length > 1} else={
      <Text testID="dns-fixed-ip" class={text()}>{ip()}</Text>
    }>
      <View class="w-[200px]">
        <ChoiceField id="dns-ip" fill dropdown success={p.status?.running} label="DNS IP"
          items={addresses().map(value => ({ value, title: value }))} value={ip()} onChange={selection.set} />
      </View>
    </If>
    <View testID="dns-help" focusable accessibilityLabel={t("dns.help")} accessibilityDescription={t("dns.info", { ip: ip() })}
      class="rounded-full focus-visible:ring-2 focus-visible:ring-ring" tooltip={
        <Tooltip delay={800} class="rounded border border-border bg-popover p-3 shadow-md"
          style={{ maxWidth: windowSize().width / 2 }}>
          <Text class="text-sm leading-5 text-popover-foreground">{t("dns.info", { ip: ip() })}</Text>
        </Tooltip>
      }>
      <Glyph name="Question" size={17} />
    </View>
  </View>
}

function Control(p: { action: Action; control(action: Action): void }) {
  const name = () => p.action === "start" ? "play" : p.action === "stop" ? "stop2" : "icon_refresh"
  return <Button testID={"dns-" + p.action} accessibilityLabel={t(p.action)}
    tooltip={<Tip text={t(p.action)} />} onPress={() => p.control(p.action)}
    class="group h-8 items-center justify-center rounded active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
    <Image src={icon(name())} class={(p.action === "restart" ? "size-[23px]" : "size-[21px]") +
      (p.action === "stop" ? " tint-success" : " tint-foreground") + " group-hover:tint-warning"} />
  </Button>
}

const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const

function Row(p: { item?: LogEntry }) {
  const style = () => p.item ? "text-sm text-foreground" : "text-sm font-bold text-muted-foreground"
  return <View class={"flex-row items-center h-[60px] shrink-0 border-b border-border/60 " +
    (p.item ? "hover:bg-dropdown-focus" : "")}>
    <View class="min-w-0 flex-1 pl-8 pr-2" selectable>
      <Text class={style()} style={clip}>{p.item?.host ?? "host"}</Text>
    </View>
    <Text class={style() + " w-[240px] px-2"} style={clip}>{p.item?.ip ?? "IP Address"}</Text>
    <Text class={style() + " w-[120px] px-2"} style={clip}>{p.item ? String(p.item.ttl) : "TTL"}</Text>
  </View>
}

export function Service(p: Props) {
  cleanup(untracked(() => p.observe()))
  return <View testID="dns-service" class="flex-1 min-h-0 min-w-0 px-[18px]">
    <Address status={p.status} />
    <View class="flex-1 min-h-0 pt-[30px] pb-5">
      <View class={panel + " shadow-md"}>
        <View class="flex-row shrink-0 items-center justify-between px-3 py-[13px] border-b border-border">
          <View class="flex-row items-center gap-5">
            <If when={p.busy} else={
              <If when={p.status?.running} else={<Control action="start" control={p.control} />}>
                <Control action="stop" control={p.control} />
                <Control action="restart" control={p.control} />
              </If>
            }>
              <Image src={icon("Loading")} accessibilityLabel={t("loading")}
                class={"size-[21px] tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
            </If>
          </View>
          <Button testID="dns-clear" onPress={p.clear} disabled={p.clearing} accessibilityLabel={t("clear")}
            class={button + " h-8 border border-border bg-card px-[15px]"}>
            <Text class="text-sm font-medium text-dialog-foreground">{t("clear")}</Text>
          </Button>
        </View>
        <View class="flex-1 min-h-0 pr-1.5">
          <Row />
          <If when={p.rows.length} else={
            <View class="items-center py-10 gap-5">
              <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
              <Text class="text-sm leading-[24px] text-muted-foreground">{t("dns.empty")}</Text>
            </View>
          }>
            <List testID="dns-history" class="flex-1 min-h-0" accessibilityLabel={t("dns.history")} each={p.rows}
              estimatedItemSize={60} keyExtractor={(row, index) => row.host + "/" + row.ip + "/" + (p.rows.length - index)}>
              {item => <Row item={item()} />}
            </List>
          </If>
        </View>
      </View>
    </View>
  </View>
}
