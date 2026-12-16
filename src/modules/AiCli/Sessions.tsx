import { cleanup, Clipboard, colorScheme, computed, effect, Image, List, reduceMotion, signal, Text, untracked, View, type JSX } from "nsh"
import { Button, Checkbox, Input, Menu, MenuItem, Tooltip } from "nsh/base"
import { button, confirm, font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { serviceText } from "./lang"
import { sessionGroups, setSelection, type SessionModel } from "./SessionState"
import type { Session } from "./Wire"
import ArrowRight from "../../../assets/icons/element-plus/ArrowRight.svg"
import RefreshLeft from "../../../assets/icons/element-plus/RefreshLeft.svg"
import VideoPlay from "../../../assets/icons/element-plus/VideoPlay.svg"
import MoreFilled from "../../../assets/icons/element-plus/MoreFilled.svg"
import Download from "../../../assets/icons/element-plus/Download.svg"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"
export { createSessions } from "./SessionState"

registerMessages("aiSessions", {
  incomplete: ["Session deleted. Some local files could not be removed.", "会话已删除，部分本地文件未能清理。"],
  search: ["Search sessions", "搜索会话"],
  newSession: ["New Session", "新会话"],
  lastSession: ["Last Session", "上次会话"],
  deleted: ["Session deleted", "会话已删除"],
  resumed: ["Session resumed in terminal", "已在终端中恢复会话"],
  run: ["Run in Terminal", "在终端中运行"],
  id: ["Session ID", "会话 ID"],
  conversation: ["Conversation ID", "对话 ID"],
  title: ["Title", "标题"],
  prompt: ["Last Prompt", "最后提示词"],
  updated: ["Updated At", "更新时间"],
  action: ["Action", "操作"],
  resume: ["Resume", "恢复"],
  delete: ["Delete", "删除"],
  warning: ["Warning", "温馨提示"],
  confirm: ["Confirm the deletion?", "确认删除?"],
  all: ["Select all matching sessions", "全选符合条件的会话"],
  empty: ["No Data", "暂无数据"],
})

type Props = {
  model: SessionModel
  installing: boolean
  installEnd: boolean
  terminal(): JSX.Element
  cancel(): void
  confirm(): void
}

const label = (key: string) => t("aiSessions." + key)
const title = () => serviceText("common.session.list")
const spin = () => reduceMotion() ? "" : " animate-spin"
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
const row = "h-[59px] shrink-0 flex-row items-center mr-[6px] border-b border-border/60"
const heading = "text-sm text-muted-foreground font-semibold"
const cell = "h-full min-w-0 justify-center px-2 "
const groupId = (dir: string) => encodeURIComponent(dir)
const rowId = (item: Session) => encodeURIComponent(item.id)

function Hint(p: { text: string }) {
  return <Tooltip placement="top" delay={300} class="max-w-[480px] rounded-md border border-border bg-popover px-2 py-1">
    <Text class="text-xs text-popover-foreground">{p.text}</Text>
  </Tooltip>
}

function SelectBox(p: { id: string; label: string; checked: boolean; mixed?: boolean; change(on: boolean): void }) {
  return <Checkbox testID={p.id} accessibilityLabel={p.label} checked={p.checked} indeterminate={p.mixed}
    onChange={({ checked }) => p.change(checked)}
    class="w-[52px] h-full shrink-0 items-center justify-center focus-visible:outline"
    indicatorClass={"size-3.5 rounded-sm border border-form-border items-center justify-center " +
      "checked:bg-primary checked:border-primary indeterminate:bg-primary indeterminate:border-primary"}
    indicator={<If when={p.mixed} else={<If when={p.checked}>
      <Image src={icon("Check")} class="size-3 tint-primary-foreground" />
    </If>}><View class="w-2 h-[2px] bg-primary-foreground" /></If>} />
}

function Search(p: { value: string; change(value: string): void }) {
  return <View class="group flex-row items-center rounded h-8 mb-3 shrink-0 border border-form-border pr-1 focus-within:border-primary">
    <Input testID="ai-session-search" value={p.value} accessibilityLabel={label("search")} placeholder={label("search")}
      class="flex-1 h-full pl-[10px] text-sm text-foreground placeholder:text-disabled"
      onChange={({ value }) => p.change(value)} autoCorrect={false} autoCapitalize="none" />
    <If when={!!p.value}>
      <Button testID="ai-session-clear" class={button + " size-5 opacity-0 group-hover:opacity-100 focus-visible:opacity-100"}
        accessibilityLabel={t("clear")} onPress={() => p.change("")}>
        <Image src={icon("close")} class="size-3 tint-muted-foreground" />
      </Button>
    </If>
  </View>
}

function Directory(p: { model: SessionModel; dir: string; expanded: boolean; toggle(): void }) {
  const name = () => p.dir || "Unknown"
  const launch = (mode: "new" | "last") => {
    void p.model.launch({ mode, id: "", workDir: p.dir })
  }
  return <View class={"flex-row h-[49px] items-center min-w-0 " + (p.expanded ? "" : "border-b border-border/60")}>
    <Button testID={"ai-session-dir-" + groupId(p.dir)} class="flex-1 h-full min-w-0 justify-center focus-visible:outline active:opacity-70"
      accessibilityLabel={name()} accessibilityState={{ expanded: p.expanded }} onPress={() => p.toggle()}>
      <Text class="text-[13px] font-medium text-foreground" style={clip}>{name()}</Text>
    </Button>
    <View class="ml-auto flex-row shrink-0 gap-2">
      <Button testID={"ai-session-new-" + groupId(p.dir)} class={link + " size-[22px]"}
        accessibilityLabel={label("newSession") + " · " + name()} tooltip={<Hint text={label("newSession")} />}
        disabled={p.model.opening(p.dir)} onPress={() => launch("new")}>
        <Image src={icon("terminal")} class="size-4 tint-dialog-foreground group-hover:tint-primary" />
      </Button>
      <Button testID={"ai-session-last-" + groupId(p.dir)} class={link + " size-[22px] mr-3"}
        accessibilityLabel={label("lastSession") + " · " + name()} tooltip={<Hint text={label("lastSession")} />}
        disabled={p.model.opening(p.dir)} onPress={() => launch("last")}>
        <Image src={RefreshLeft} class="size-4 tint-dialog-foreground group-hover:tint-primary" />
      </Button>
    </View>
    <Button testID={"ai-session-toggle-" + groupId(p.dir)} class={link + " w-[21px] h-full"}
      accessibilityLabel={name()} accessibilityState={{ expanded: p.expanded }} onPress={() => p.toggle()}>
      <Image src={ArrowRight} class={"size-[13px] mr-2 tint-muted-foreground" +
        (p.expanded ? " rotate-90" : "") + (reduceMotion() ? "" : " transition-transform duration-150")} />
    </Button>
  </View>
}

async function copy(value: string) {
  try {
    if (await Clipboard.writeText(value) !== "failed") {
      notify("aiCliService.base.copySuccess")
      return
    }
  } catch { /* Session identifiers do not belong in notification history. */ }
  notify("clipboardError", undefined, true)
}

function RowMenu(p: { model: SessionModel; item: Session; openFor: string; setOpen(id: string): void; remove(item: Session): void }) {
  const action = (mode: "resume" | "delete" | "export", text: string, svg: typeof VideoPlay) =>
    <MenuItem testID={"ai-session-" + mode + "-" + rowId(p.item)} accessibilityLabel={text}
      disabled={mode === "delete" && p.model.deleting()}
      class="flex-row items-center py-2 px-[15px] hover:bg-primary focus:bg-primary"
      onSelect={() => {
        if (mode === "delete") p.remove(p.item)
        else void p.model.launch({ mode, id: p.item.id, workDir: p.item.workDir })
      }}>
      <Image src={svg} class="size-[13px] tint-primary-foreground" />
      <Text class="ml-3 text-sm text-primary-foreground">{text}</Text>
    </MenuItem>
  return <View class="shrink-0 w-20 h-full justify-center items-center">
    <Menu open={p.openFor === p.item.id} onOpenChange={e => p.setOpen(e.open ? p.item.id : "")}
      placement="left" align="start" offset={12}
      popupClass={"rounded bg-foreground dark:bg-onboarding-card shadow-md" + (reduceMotion() ? "" : " transition-opacity duration-150")}
      popupStartingClass={reduceMotion() ? "" : "opacity-0"} popupEndingClass={reduceMotion() ? "" : "opacity-0"}
      trigger={<Button testID={"ai-session-more-" + rowId(p.item)}
        class={link + " size-5"} accessibilityLabel={label("action") + " · " + p.item.id}>
        <Image src={MoreFilled} class="size-3.5 tint-dialog-foreground group-hover:tint-primary" />
      </Button>}>
      {action("resume", label("resume"), VideoPlay)}
      <If when={p.model.id === "kimi"}>{action("export", serviceText("kimi.cmd.export"), Download)}</If>
      {action("delete", label("delete"), icon("Delete"))}
    </Menu>
  </View>
}

function idColumn(model: SessionModel) {
  if (model.id === "antigravity") return "w-[320px] shrink-0"
  return (model.id === "openCode" ? "w-[220px]" : "w-[180px]") + " shrink-0 items-center"
}

function Header(p: { model: SessionModel; dir: string; all: boolean; partial: boolean; change(checked: boolean): void }) {
  return <View class={row} role="row">
    <SelectBox id={"ai-session-all-" + groupId(p.dir)} label={label("all")} checked={p.all}
      mixed={p.partial} change={p.change} />
    <View class={cell + idColumn(p.model)}>
      <Text class={heading}>{label(p.model.id === "antigravity" ? "conversation" : "id")}</Text>
    </View>
    <If when={p.model.id !== "antigravity"}>
      <View class={cell + (p.model.id === "openCode" ? "flex-1" : "w-[200px] shrink-0")}>
        <Text class={heading}>{label("title")}</Text>
      </View>
    </If>
    <If when={p.model.id !== "openCode"}>
      <View class={cell + "flex-1"}>
        <Text class={heading} style={clip}>{label(p.model.id === "antigravity" ? "updated" : "prompt")}</Text>
      </View>
    </If>
    <View class="w-20 shrink-0 items-center"><Text class={heading}>{label("action")}</Text></View>
  </View>
}

function SessionRow(p: {
  model: SessionModel
  item: Session
  checked: boolean
  openFor: string
  setOpen(id: string): void
  select(on: boolean): void
  remove(item: Session): void
}) {
  const resume = () => { void p.model.launch({ mode: "resume", id: p.item.id, workDir: p.item.workDir }) }
  return <View class={row + " hover:bg-accent"} role="row">
    <SelectBox id={"ai-session-check-" + rowId(p.item)} label={p.item.id} checked={p.checked} change={p.select} />
    <Button testID={"ai-session-copy-" + rowId(p.item)} class={cell + idColumn(p.model) + " group focus-visible:outline active:opacity-70"}
      accessibilityLabel={t("copy") + " · " + p.item.id} tooltip={<Hint text={p.item.id} />}
      onPress={() => void copy(p.item.id)}>
      <Text class={font + " group-hover:text-dialog-warning"} style={clip}>{p.item.id}</Text>
    </Button>
    <Button testID={"ai-session-row-" + rowId(p.item)} class="flex-row h-full min-w-0 flex-1 focus-visible:outline active:opacity-70"
      accessibilityLabel={label("resume") + " · " + (p.item.title || p.item.id)} onPress={resume}>
      <If when={p.model.id !== "antigravity"}>
        <View class={cell + (p.model.id === "openCode" ? "flex-1" : "w-[200px] shrink-0")}
          tooltip={<Hint text={p.item.title} />}>
          <Text class={font} style={clip}>{p.item.title}</Text>
        </View>
      </If>
      <If when={p.model.id === "antigravity"}>
        <View class={cell + "flex-1"}>
          <Text class="text-sm text-muted-foreground" style={clip}>
            {p.item.updatedAt ? new Date(p.item.updatedAt).toLocaleString() : ""}
          </Text>
        </View>
      </If>
      <If when={p.model.id !== "openCode" && p.model.id !== "antigravity"}>
        <View class={cell + "flex-1"} tooltip={<Hint text={p.item.lastPrompt} />}>
          <Text class="text-sm text-muted-foreground" style={clip}>{p.item.lastPrompt}</Text>
        </View>
      </If>
    </Button>
    <RowMenu model={p.model} item={p.item} openFor={p.openFor} setOpen={p.setOpen} remove={p.remove} />
  </View>
}

type Entry = { key: string; dir: string; expanded?: boolean; header?: boolean; item?: Session; last?: boolean }

export function AiCliSessions(p: Props) {
  const search = signal("")
  const expanded = signal(new Set<string>())
  const selected = signal(new Set<string>())
  const confirming = signal(false)
  const openFor = signal("")
  const groups = computed(() => sessionGroups(p.model.rows(), search()))
  const visible = computed(() => groups().flatMap(group => group.rows.map(item => item.id)))
  const count = computed(() => visible().filter(id => selected().has(id)).length)
  const all = () => count() > 0 && count() === visible().length
  const partial = () => count() > 0 && count() < visible().length
  const busy = () => confirming() || p.model.deleting()
  const terminal = () => p.model.id === "kimi" && p.installing
  // Each expanded table is as tall as all of its rows in Sessions.vue. Keep
  // one scrollbar and one recycled list even with many groups expanded.
  const entries = computed(() => {
    const items: Entry[] = []
    for (const group of groups()) {
      const dir = group.workDir
      const open = expanded().has(dir)
      items.push({ key: "dir:" + dir, dir, expanded: open })
      if (!open) continue
      items.push({ key: "header:" + dir, dir, header: true })
      group.rows.forEach((item, i) => {
        items.push({ key: "row:" + item.id, dir, item, last: i + 1 === group.rows.length })
      })
    }
    return items
  })
  function toggle(dir: string) {
    expanded.set(setSelection(expanded(), [dir], !expanded().has(dir)))
  }
  function select(ids: string[], checked: boolean) {
    selected.set(setSelection(selected(), ids, checked))
  }
  let active = true
  cleanup(() => { active = false })
  async function remove(ids: string[]) {
    if (!ids.length || busy()) return
    confirming.set(true)
    try {
      if (!await confirm(label("warning"), label("confirm")) || !active) return
      const available = new Set(p.model.rows().map(item => item.id))
      await p.model.remove(ids.filter(id => available.has(id)))
    } catch {
      if (active) notify("operationFailed", undefined, true)
    } finally {
      if (active) confirming.set(false)
    }
  }
  effect(() => {
    entries()
    openFor.set("")
  })
  effect(() => {
    const available = new Set(p.model.rows().map(item => item.id))
    untracked(() => selected.set(new Set([...selected()].filter(id => available.has(id)))))
  })
  untracked(() => { void p.model.refresh() })

  return <View testID="ai-sessions" class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
      <View class="flex-row items-center">
        <Text class={font}>{title()}</Text>
        <Button testID="ai-session-delete-selected" class={link + " ml-3 size-6"}
          accessibilityLabel={label("delete")} tooltip={<Hint text={label("delete")} />}
          disabled={!selected().size || busy()} onPress={() => void remove([...selected()])}>
          <Image src={icon("Delete")} class="size-[18px] tint-error-label" />
        </Button>
      </View>
      <Button testID="ai-session-refresh" class={link + " size-[30px]"} accessibilityLabel={t("refresh")}
        disabled={p.model.loading()} onPress={() => void p.model.refresh()}>
        <Image src={icon("icon_refresh")}
          class={"size-6 tint-dialog-foreground group-hover:tint-primary" + (p.model.loading() ? spin() : "")} />
      </Button>
    </View>
    <View class="flex-1 min-h-0 min-w-0 overflow-hidden">
      <If when={terminal()} else={
        <View class="p-5 flex-1 min-h-0 min-w-0 overflow-hidden">
          <Search value={search()} change={next => search.set(next)} />
          <If when={entries().length} else={
            <View testID="ai-session-empty" class="py-10 items-center gap-5">
              <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
              <Text class="text-sm text-muted-foreground">{label("empty")}</Text>
            </View>
          }>
            <List testID="ai-session-list" class="flex-1 min-h-0 border-t border-border/60"
              each={entries()} estimatedItemSize={59} keyExtractor={entry => entry.key} accessibilityLabel={title()}>
              {entry => <View>
                <If when={entry().item} else={
                  <If when={entry().header} else={
                    <Directory model={p.model} dir={entry().dir} expanded={!!entry().expanded}
                      toggle={() => toggle(entry().dir)} />
                  }>
                    <Header model={p.model} dir={entry().dir} all={all()} partial={partial()}
                      change={on => select(visible(), on)} />
                  </If>
                }>{item => <SessionRow model={p.model} item={item()} checked={selected().has(item().id)}
                  openFor={openFor()} setOpen={id => openFor.set(id)}
                  select={on => select([item().id], on)} remove={target => void remove([target.id])} />}</If>
                <If when={entry().last}><View class="h-[26px] border-b border-border/60" /></If>
              </View>}
            </List>
          </If>
        </View>
      }>
        <View testID="ai-session-terminal" class="flex-1 min-h-0 min-w-0 overflow-hidden p-5">{p.terminal()}</View>
      </If>
      <If when={p.model.loading()}>
        <View testID="ai-session-loading" class="absolute inset-0 justify-center items-center bg-card/80"
          accessibilityState={{ busy: true }}>
          <Image src={icon("Loading")} class={"size-10 tint-primary" + spin()} accessibilityLabel={t("loading")} />
        </View>
      </If>
    </View>
    <If when={terminal()}>
      <View class="shrink-0 flex-row py-[18px] px-5 border-t border-border">
        <If when={p.installEnd} else={
          <Button testID="ai-session-cancel" class={button + " h-8 px-[15px] border border-form-border bg-card"}
            onPress={() => p.cancel()}><Text class={font}>{t("cancel")}</Text></Button>
        }>
          <Button testID="ai-session-confirm" class={button + " h-8 px-[15px] bg-primary hover:bg-primary-hover"}
            onPress={() => p.confirm()}><Text class="text-sm text-primary-foreground">{serviceText("base.confirm")}</Text></Button>
        </If>
      </View>
    </If>
  </View>
}
