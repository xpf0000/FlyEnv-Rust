import { cleanup, Clipboard, Image, openUrl, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog as Modal, Popover } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { LogView } from "../../components/Log"
import { confirm, font, panel, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { TunnelDialog, type Dialog } from "./Dialogs"
import type { Action, Operations, Rule, State, Tunnel } from "./Wire"

registerMessages("tunnel", {
  add: ["Add a tunnel", "添加隧道"],
  limit: ["Without obtaining a license, You can only create one tunnel and one set of host records.",
    "未获得许可证, 只可以创建一个隧道， 一组解析"],
  log: ["Log", "日志"],
  remove: ["Delete", "删除"],
  question: ["Are you sure?", "确定吗？"],
  empty: ["No Data", "暂无数据"],
  expand: ["Expand or collapse rules", "展开或收起规则"],
})
type Props = {
  client: ModuleClient<Installation, Operations>
  state: State
  pending: string[]
  control(item: Tunnel, action: Action): Promise<boolean>
  refresh(): Promise<boolean>
}
const center = "w-[100px] shrink-0 flex-row items-center justify-center"
const row = "flex-row items-center border-b border-border shrink-0"
const link = "items-center justify-center rounded focus-visible:outline"
const head = "text-sm text-muted-foreground"

function Add(p: { id: string; locked: boolean; press(): void }) {
  return <Button testID={p.id} class={link + " size-6"} accessibilityLabel={p.locked ? t("tunnel.limit") : t("tunnel.add")}
    tooltip={p.locked ? <Tip text={t("tunnel.limit")} /> : undefined}
    onPress={() => { if (!p.locked) p.press() }}>
    <Image src={icon(p.locked ? "lock" : "Plus")}
      class={"size-[16px] " + (p.locked ? "tint-[#e6a23c]" : "tint-foreground hover:tint-primary")} />
  </Button>
}

function Address(p: { value: string; url: string; running: boolean }) {
  return <View class="flex-1 min-w-0 px-3" tooltip={<Tip text={p.value} />}>
    <Button class="h-8 justify-center min-w-0" onPress={() => { if (p.running) void openUrl(p.url).catch(fail) }}>
      <Text class={"text-sm " + (p.running ? "text-success" : "text-muted-foreground")}
        style={{numberOfLines:1}}>{p.value}</Text>
    </Button>
  </View>
}

export function TunnelList(p: Props) {
  const dialog = signal<Dialog | null>(null)
  const logs = signal("")
  const menu = signal("")
  const locked = () => !p.state.licensed && !!p.state.items.length
  async function remove(item: Tunnel, rule?: Rule) {
    try {
      if (!await confirm(t("tunnel.question"),rule ? rule.subdomain + "." + rule.zoneName : item.tunnelName)) return
      await p.client.specific("delete", { id: item.id, revision: item.revision, ruleId: rule?.id ?? "" })
      await p.refresh()
    } catch (error) { fail(error) }
  }
  async function copy(item: Tunnel, token: boolean) {
    try {
      const ok = token ? await p.client.specific("copyToken", { id:item.id, revision:item.revision }) :
        await Clipboard.writeText(item.tunnelName) !== "failed"
      notify(ok ? "copied" : "clipboardError", undefined, !ok)
    } catch (error) { fail(error) }
  }
  function Menu(q: { item: Tunnel; rule?: Rule }) {
    const id = () => q.rule?.id ?? q.item.id
    const visible = () => menu() === id()
    let timer: ReturnType<typeof setTimeout> | undefined
    let pressed = false
    const clear = () => clearTimeout(timer)
    function close() {
      clear()
      pressed = false
      if (visible()) menu.set("")
    }
    cleanup(close)
    function enter() {
      clear()
      if (visible()) return
      const previous = menu()
      timer = setTimeout(() => {
        if (menu() && menu() !== previous) return
        pressed = false
        menu.set(id())
      }, 180)
    }
    function leave() {
      clear()
      if (!pressed) timer = setTimeout(close, 220)
    }
    function entry(action: string, glyph: string, label: string, press: () => void) {
      return <Button testID={"tunnel-" + action + "-" + id()} onPress={() => { close(); press() }}
        class="h-9 flex-row items-center gap-3 px-[15px] hover:bg-accent focus-visible:bg-accent">
        <Image src={icon(glyph)} class="size-[13px] tint-foreground" />
        <Text class={font}>{label}</Text>
      </Button>
    }
    return <View class={center}>
      <Popover open={visible()} placement="bottom" onOpenChange={({open}) => {
          if (!open) return close()
          clear()
          pressed = true
          menu.set(id())
        }}
        popupClass="rounded shadow-md bg-popover border border-border"
        trigger={<Button testID={"tunnel-menu-" + id()} accessibilityLabel={t("action")}
          onMouseEnter={enter} onMouseLeave={leave} class={link + " size-8"}>
          <Image src={icon("more1")} class="size-[22px] tint-foreground" />
        </Button>}>
        <View class="py-[5px]" onMouseEnter={clear} onMouseLeave={leave}>
          {entry("edit","edit",t("tunnelForm.edit"),() => dialog.set(q.rule ?
            { kind:"editRule",item:q.item,rule:q.rule } : { kind:"edit",item:q.item }))}
          <If when={!q.rule}>{entry("logs","log",t("tunnel.log"),() => logs.set(q.item.id))}</If>
          {entry("delete","trash",t("tunnel.remove"),() => void remove(q.item,q.rule))}
        </View>
      </Popover>
    </View>
  }
  function controls(item: () => Tunnel) {
    function action(name: Action, glyph: string, color: string) {
      return <Button testID={"tunnel-" + name + "-" + item().id} class={link + " size-7 " + color}
        accessibilityLabel={t(name)} tooltip={<Tip text={t(name)} />} onPress={() => void p.control(item(),name)}>
        <Image src={icon(glyph)} class={"size-[18px] " + (name === "stop" ? "tint-success" : "tint-foreground")} />
      </Button>
    }
    return <View class={center}>
      <If when={item().busy || p.pending.includes(item().id)} else={
        <If when={!!item().pid} else={action("start","play","opacity-0 group-hover/tunnel:opacity-100 focus-visible:opacity-100")}>
          {action("stop","stop2","")}{action("restart","icon_refresh","")}
        </If>}>
        <Image src={icon("Loading")} class="size-4 tint-primary animate-spin" />
      </If>
    </View>
  }
  function Item(q: { item: Tunnel }) {
    const item = () => q.item
    const expanded = signal(true)
    return <View class="shrink-0">
      <View class={row + " h-[50px] group/tunnel hover:bg-accent"}>
        <Button class={link + " w-[48px] h-9"} testID={"tunnel-expand-" + item().id}
          accessibilityLabel={t("tunnel.expand")} onPress={() => expanded.set(!expanded())}>
          <Text class={head}>{expanded() ? "﹀" : "›"}</Text>
        </Button>
        <Button class="flex-1 min-w-0 px-3 h-8 justify-center" accessibilityLabel="ApiToken"
          testID={"tunnel-copy-" + item().id} onPress={() => void copy(item(),true)}>
          <Text class={font + " hover:text-yellow-500"}>••••••••••••</Text>
        </Button>
        <Button class="flex-1 min-w-0 px-3 h-8 justify-center" tooltip={<Tip text={item().tunnelName} />}
          onPress={() => void copy(item(),false)}>
          <Text class={font + " hover:text-yellow-500"} style={{numberOfLines:1}}>{item().tunnelName}</Text>
        </Button>
        {controls(item)}
        <Menu item={item()} />
      </View>
      <If when={expanded()}>
        <View class="pl-5 pb-2 border-b border-border">
          <View class={row + " h-[58px] gap-3 justify-between pr-3"}>
            <Text class={font}>{t("tunnelForm.rule")}</Text>
            <Add id={"tunnel-add-rule-" + item().id} locked={locked() && item().dns.length > 0}
              press={() => dialog.set({kind:"addRule",item:item()})} />
          </View>
          <View class={row + " h-[48px] pl-[30px]"}>
            <Text class={head + " flex-1 px-3"}>{t("tunnelForm.online")}</Text>
            <Text class={head + " flex-1 px-3"}>{t("tunnelForm.local")}</Text>
            <View class="w-[200px]" />
            <View class={center}><Text class={head}>{t("action")}</Text></View>
          </View>
          <Each of={item().dns} key={r => r.id}>{rule => {
            const host = () => rule().subdomain + "." + rule().zoneName
            const local = () => (rule().protocol || "http") + "://" + rule().localService
            return <View class={row + " h-[50px] pl-[30px] hover:bg-accent"}>
              <Address value={host()} url={"http://" + host()} running={!!item().pid} />
              <Address value={local()} url={local()} running={!!item().pid} />
              <View class="w-[200px]" />
              <Menu item={item()} rule={rule()} />
            </View>
          }}</Each>
          <If when={!item().dns.length}><Empty /></If>
        </View>
      </If>
    </View>
  }
  function Empty() {
    return <View class="h-[60px] items-center justify-center"><Text class={head}>{t("tunnel.empty")}</Text></View>
  }
  return <View testID="tunnel-list" class="flex-1 min-h-0">
    <View class={panel + " shadow-md"}>
      <View class={row + " h-[53px] justify-between px-3"}>
        <Text class={font}>Cloudflare Tunnel</Text>
        <Add id="tunnel-add" locked={locked()} press={() => dialog.set({kind:"add"})} />
      </View>
      <View class={row + " h-[48px] pl-[48px]"}>
        <Text class={head + " flex-1 px-3"}>ApiToken</Text>
        <Text class={head + " flex-1 px-3"}>Tunnel Name</Text>
        <View class={center}><Text class={head}>{t("service")}</Text></View>
        <View class={center}><Text class={head}>{t("action")}</Text></View>
      </View>
      <Scroll class="flex-1 min-h-0">
        <Each of={p.state.items} key={item => item.id}>{item => <Item item={item()} />}</Each>
        <If when={!p.state.items.length}><Empty /></If>
      </Scroll>
    </View>
    <If when={!!dialog()}><TunnelDialog dialog={dialog()!} client={p.client} items={p.state.items}
      close={() => dialog.set(null)} saved={() => { dialog.set(null); void p.refresh() }} /></If>
    <If when={!!logs()}>
      <Modal backdropClass="bg-black/50" class="ml-auto h-full bg-card" style={{width:windowSize().width * 0.75}} closeOnBackdropPress={false}
        onOpenChange={({open}) => { if (!open) logs.set("") }} accessibilityLabel={t("tunnel.log")}>
        <Button class="h-[56px] bg-form-nav flex-row items-center gap-3 pl-3 pr-5" testID="tunnel-log-close" onPress={() => logs.set("")}>
          <Image src={icon("delete")} class="size-4 tint-foreground" /><Text class={font}>{t("tunnel.log")}</Text>
        </Button>
        <LogView editorId="tunnel-log" label={t("tunnel.log")} presentation="drawer"
          read={cursor => p.client.readLog(logs() + "-error",cursor)}
          clear={cursor => p.client.clearConfirmedLog(logs() + "-error",cursor)}
          reveal={() => p.client.revealLog(logs() + "-error")} fail={fail} />
      </Modal>
    </If>
  </View>
}
