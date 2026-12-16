import { cleanup, Clipboard, colorScheme, Image, List, reduceMotion, signal, Text, View, type JSX } from "nsh"
import { Button } from "nsh/base"
import { button, ChoiceField, confirm, font, panel, Tip } from "../UI"
import { icon } from "../UI/icons"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { FtpDialog } from "./Add"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"

registerMessages("ftp", {
  username: ["Username", "用户名"],
  password: ["Password", "密码"],
  root: ["Root Directory", "根目录"],
  empty: ["No Data", "暂无数据"],
  setup: ["Setup", "操作"],
  delete: ["Delete", "删除"],
  question: ["Are you sure?", "确定执行此操作?"],
  deleteQuestion: ["Confirm the deletion?", "确认删除?"],
  address: ["FTP address", "FTP 地址"],
  copied: ["Copied to clipboard!", "已复制到剪贴板"],
})

export type User = { user: string; pass: string; dir: string }
export type Outcome = boolean | "directory" | "savedWithWarning"
type Action = "start" | "stop" | "restart"
type Props = {
  pure: boolean
  version?: () => JSX.Element
  disabled: boolean
  stopping?: boolean
  running: boolean
  busy: boolean
  users: User[]
  port: number
  addresses: string[]
  control(action: Action): void
  save(user: User, editing: boolean): Promise<Outcome>
  remove(user: User): Promise<Outcome>
  password(): Promise<string>
  open(user: User): Promise<boolean>
}

const row = "h-[60px] shrink-0 flex-row items-center border-b border-border/60 mr-[6px]"
const username = "w-[200px] shrink-0 pl-8 pr-2"
const password = "w-[200px] shrink-0 px-2"
const root = "flex-1 min-w-0 px-2"
const actions = "w-[100px] shrink-0 flex-row items-center justify-center"
const heading = "text-sm font-semibold text-muted-foreground"
const target = "group rounded focus-visible:outline active:opacity-70 disabled:opacity-40"
const cell = target + " h-10 justify-center "
const text = font + " group-hover:text-primary"
const loopback = "127.0.0.1"

async function copy(value: string) {
  try {
    if (await Clipboard.writeText(value) !== "failed") {
      notify("ftp.copied")
      return
    }
  } catch { /* Never send copied credentials to the notification history. */ }
  notify("clipboardError", undefined, true)
}

function Spinner() {
  return <Image accessibilityLabel={t("loading")} src={icon("Loading")}
    class={"size-4 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
}

function Control(p: { action: Action; disabled: boolean; control(action: Action): void }) {
  const restart = p.action === "restart"
  const stop = p.action === "stop"
  return <Button testID={"ftp-" + p.action} accessibilityLabel={t(p.action)} tooltip={<Tip text={t(p.action)} />}
    disabled={p.disabled} onPress={() => p.control(p.action)}
    class={target + " h-8 justify-center " + (restart ? "w-[23px] ml-5" : "w-[21px]")}>
    <Image src={icon(restart ? "icon_refresh" : stop ? "stop2" : "play")}
      class={(restart ? "size-[23px]" : "size-[21px]") + " " +
        (p.disabled ? "tint-disabled" : (stop ? "tint-success" : "tint-foreground") + " group-hover:tint-warning")} />
  </Button>
}

// FTP and FTPSRV share the service card. The Pure-FTPd provider owns version selection.
export function FtpService(p: Props) {
  const dialog = signal<{ item?: User } | null>(null)
  const confirming = signal(false)
  const removing = signal(false)
  const address = signal("")
  const choices = () => [...new Set([loopback, ...p.addresses])].map(ip => ({ title: ip, value: ip }))
  const selected = () => address() && (address() === loopback || p.addresses.includes(address()))
    ? address() : p.addresses.find(ip => ip !== loopback) ?? loopback
  const link = () => "ftp://" + selected() + ":" + p.port
  const unavailable = () => p.busy || (p.pure && p.disabled)
  const locked = () => unavailable() || confirming() || removing()
  let active = true
  cleanup(() => { active = false })
  function edit(item?: User) {
    if (!locked() && !dialog()) dialog.set({ item })
  }
  async function open(item: User) {
    try {
      if (!await p.open(item) && active) notify("operationFailed", undefined, true)
    } catch {
      if (active) notify("operationFailed", undefined, true)
    }
  }
  async function remove(item: User) {
    if (locked() || dialog()) return
    confirming.set(true)
    try {
      const accepted = await confirm(t(p.pure ? "ftp.question" : "ftp.deleteQuestion"), item.user)
      if (!accepted || !active || unavailable()) return
      if (!p.users.some(row => row.user === item.user && row.dir === item.dir && row.pass === item.pass)) {
        notify("ftpForm.changed", undefined, true)
        return
      }
      removing.set(true)
      if (await p.remove(item) === true && active) notify("success")
    } catch {
      if (active) notify("operationFailed", undefined, true)
    } finally {
      if (active) {
        removing.set(false)
        confirming.set(false)
      }
    }
  }
  function Account(q: { item: User }) {
    const id = () => encodeURIComponent(q.item.user)
    return <View class={row + " hover:bg-accent"}>
      <Button testID={"ftp-copy-user-" + id()} class={cell + username}
        accessibilityLabel={t("copy") + " · " + q.item.user} onPress={() => void copy(q.item.user)}>
        <Text class={text} style={{ numberOfLines: 1 }}>{q.item.user}</Text>
      </Button>
      <Button testID={"ftp-copy-pass-" + id()} class={cell + password}
        accessibilityLabel={t("copy") + " · " + t("ftp.password") + " · " + q.item.user}
        onPress={() => void copy(q.item.pass)}>
        <Text class={text} style={{ numberOfLines: 1 }}>{q.item.pass}</Text>
      </Button>
      <Button testID={"ftp-open-" + id()} class={cell + root}
        accessibilityLabel={q.item.dir} tooltip={<Tip text={q.item.dir} />} onPress={() => void open(q.item)}>
        <Text class={text + " select-text"} style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{q.item.dir}</Text>
      </Button>
      <View class={actions}>
        <Button testID={"ftp-edit-" + id()} accessibilityLabel={t("ftpForm.edit") + " · " + q.item.user}
          disabled={locked()} onPress={() => edit(q.item)} class={target + " size-[31px] justify-center items-center"}>
          <Image src={icon("Edit")} class="size-[15px] tint-foreground group-hover:tint-primary" />
        </Button>
        <Button testID={"ftp-delete-" + id()} accessibilityLabel={t("ftp.delete") + " · " + q.item.user}
          disabled={locked()} onPress={() => void remove(q.item)} class={target + " size-[31px] justify-center items-center"}>
          <Image src={icon("Delete")} class="size-[15px] tint-foreground group-hover:tint-primary" />
        </Button>
      </View>
    </View>
  }
  return <View testID="ftp-service" class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between py-[13px] px-3 border-b border-border">
      <View class="shrink-0 flex-row items-center">
        <If when={p.busy} else={
          <If when={p.running || p.stopping} else={<Control action="start" disabled={p.disabled} control={p.control} />}>
            <Control action="stop" disabled={false} control={p.control} />
            <If when={p.running}><Control action="restart" disabled={p.disabled} control={p.control} /></If>
          </If>
        }><Spinner /></If>
        <If when={p.running}>
          <View class="flex-row items-center gap-1 ml-[20px]">
            <Button testID="ftp-prefix" accessibilityLabel={t("copy") + " · " + link()} class={target + " h-8 justify-center"}
              onPress={() => void copy(link())}><Text class="text-sm font-bold text-success">ftp://</Text></Button>
            <If when={choices().length > 1} else={<Text class="text-sm font-bold text-success">{selected()}</Text>}>
              <View class="w-[150px]">
                <ChoiceField id="ftp-address" label={t("ftp.address")} fill success dropdown
                  items={choices()} value={selected()} onChange={ip => { address.set(ip); void copy(link()) }} />
              </View>
            </If>
            <Button testID="ftp-suffix" accessibilityLabel={t("copy") + " · " + link()} class={target + " h-8 justify-center"}
              onPress={() => void copy(link())}><Text class="text-sm font-bold text-success">:{p.port}</Text></Button>
          </View>
        </If>
        <If when={!!p.version}><View class="ml-7 w-52">{p.version?.()}</View></If>
      </View>
      <Button testID="ftp-add" class={button + " h-8 rounded border border-border px-[15px]"}
        disabled={locked()} onPress={() => edit()}><Text class={font + " font-medium"}>{t("add")}</Text></Button>
    </View>
    <View class={row}>
      <Text class={heading + " " + username}>{t("ftp.username")}</Text>
      <Text class={heading + " " + password}>{t("ftp.password")}</Text>
      <Text class={heading + " " + root} style={{ numberOfLines: 1 }}>{t("ftp.root")}</Text>
      <View class={actions}><Text class={heading}>{t(p.pure ? "action" : "ftp.setup")}</Text></View>
    </View>
    <View class="flex-1 min-h-0">
      <If when={p.users.length} else={
        <View testID="ftp-empty" class="items-center py-10 gap-5">
          <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
          <Text class="text-sm leading-[24px] text-muted-foreground">{t("ftp.empty")}</Text>
        </View>
      }>
        <List testID="ftp-users" each={p.users} keyExtractor={item => item.user} estimatedItemSize={60}
          accessibilityLabel={t("ftp.username")} class="flex-1 min-h-0">
          {item => <Account item={item()} />}
        </List>
      </If>
      <If when={removing()}>
        <View class="absolute inset-0 items-center justify-center bg-card/70"><Spinner /></View>
      </If>
    </View>
    <If when={dialog()}>{draft => <FtpDialog pure={p.pure} item={draft().item} users={p.users} disabled={unavailable()}
      password={p.password} save={p.save} close={() => dialog.set(null)} />}</If>
  </View>
}
