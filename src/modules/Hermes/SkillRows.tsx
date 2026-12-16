import { Image, Scroll, signal, Text, View } from "nsh"
import { Button, Menu, MenuItem } from "nsh/base"
import { ChoiceField } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import Eye from "../../../assets/icons/eye.svg"
import Update from "../../../assets/icons/icon_refresh.svg"
import Trash from "../../../assets/icons/trash.svg"
import Restore from "../../../assets/icons/load-default.svg"
import Switch from "../../../assets/icons/switch.svg"
import Download from "../../../assets/icons/element-plus/Download.svg"
import { link, primary, secondary } from "./Controls"
import { TableViewport, Cell, Loading, NoRows, rowStyle, Search } from "./Table"
import { label } from "./lang"
import type { SkillState } from "./SkillState"
import type { Installed, Online } from "./Wire"

const actions = {
  view: ["base.info", Eye], update: ["hermes.updateSkill", Update], uninstall: ["common.action.uninstall", Trash],
  reset: ["hermes.resetSkill", Restore], enable: ["common.action.enable", Switch], disable: ["common.action.disable", Switch],
  inspect: ["common.action.preview", Eye], install: ["base.install", Download],
} as const
type Action = keyof typeof actions
export function menuItems(row: Installed | Online): Action[] {
  if (!("category" in row)) return ["inspect", "install"]
  const items: Action[] = ["view"]
  if (row.source !== "builtin") items.push("update", "uninstall")
  items.push("reset")
  if (row.enabled != null) items.push(row.enabled ? "disable" : "enable")
  return items
}
function More(p: { model: SkillState; row: Installed | Online }) {
  const model = p.model
  const select = (id: Action) => {
    const row = p.row
    if ("category" in row) {
      if (id === "view") void model.view(row)
      else void model.perform(row, id)
    } else if (id === "inspect") void model.inspect(row.name)
    else model.state.start("installSkill", row.name, () => void model.refresh())
  }
  const open = signal(false)
  return <View class="w-[100px] items-center">
    <Menu open={open()} onOpenChange={e => open.set(e.open)} placement="left" align="start" offset={12}
      popupClass="w-[150px] rounded shadow-md bg-[#91a8c4] dark:bg-[#3f4358]"
      trigger={<Button testID={"hermes-more-" + encodeURIComponent(p.row.name)} class={link + " size-[30px]"}
        accessibilityLabel={label("common.label.action") + " · " + p.row.name} disabled={model.action()}>
        <Image src={icon("more1")} class="size-[22px] tint-foreground group-hover:tint-yellow-500" />
      </Button>}>
      <Each of={menuItems(p.row)} key={id => id}>{id =>
        <MenuItem testID={"hermes-action-" + id()} accessibilityLabel={label(actions[id()][0])}
          class="h-[35.6px] flex-row items-center px-[15px] gap-3 hover:bg-[#466c99]/50 dark:hover:bg-[#4f5269] focus-visible:bg-[#466c99]/50"
          onSelect={() => select(id())}>
          <Image src={actions[id()][1]} class="size-[13px] tint-white" />
          <Text class="text-sm text-white">{label(actions[id()][0])}</Text>
        </MenuItem>
      }</Each>
    </Menu>
  </View>
}
const tones = {
  good: ["border-success/20 bg-success-alert", "text-success"],
  local: ["border-brew-warning/20 bg-brew-warning/10", "text-brew-warning"],
  off: ["border-destructive/20 bg-destructive/10", "text-destructive"],
  info: ["border-disabled/20 bg-disabled/10", "text-disabled"],
}
function Badge(p: { name: string; tone: keyof typeof tones }) {
  return <View class={"h-5 px-[5px] rounded border justify-center " + tones[p.tone][0]}>
    <Text class={"text-xs " + tones[p.tone][1]}>{label(p.name)}</Text>
  </View>
}
export function InstalledRows(p: { model: SkillState }) {
  const m = p.model
  m.search.set("")
  const rows = () => m.installed().filter(r => [r.name, r.category].some(text => text.toLowerCase().includes(m.search().trim().toLowerCase())))
  return <View class="flex-1 min-h-0">
    <TableViewport min={730}>
      <View class={rowStyle}>
        <View class="flex-1 pl-9 pr-3 flex-row items-center gap-2">
          <Text class="text-sm font-semibold text-muted-foreground">{label("common.label.name")}</Text>
          <View class="flex-1 max-w-[140px]"><Search id="hermes-filter" small placeholder={label("common.action.search")}
            value={m.search()} change={m.search.set} /></View>
        </View>
        <Cell head width="flex-1" text={label("hermes.categoryName")} />
        <Cell head width="w-[100px]" text={label("common.label.source")} />
        <Cell head width="w-[120px]" text={label("hermes.trust")} />
        <Cell head center width="w-[90px]" text={label("common.label.status")} />
        <Cell head center width="w-[100px]" text={label("common.label.action")} />
      </View>
      <If when={rows().length > 0} else={<View class="flex-1 justify-center"><NoRows /></View>}>
        <Scroll class="flex-1 min-h-0">
          <Each of={rows()} key={r => r.category + "/" + r.name}>{row =>
            <View class={rowStyle}>
              <Cell width="flex-1 pl-9" text={row().name} press={() => void m.perform(row(), "file")} />
              <Cell width="flex-1" text={row().category} press={() => void m.perform(row(), "category")} />
              <View class="w-[100px] pl-3 items-start">
                <Badge tone={row().source === "builtin" ? "info" : row().source === "hub" ? "good" : "local"}
                  name={row().source === "builtin" ? "common.skills.builtin" : row().source === "hub" ? "hermes.hub" : "common.value.local"} />
              </View>
              <Cell width="w-[120px]" text={row().trust} />
              <View class="w-[90px] items-center">
                <Badge name={row().enabled == null ? "unknown" : row().enabled ? "common.state.enabled" : "common.state.disabled"}
                  tone={row().enabled == null ? "info" : row().enabled ? "good" : "off"} />
              </View>
              <More model={m} row={row()} />
            </View>
          }</Each>
        </Scroll>
      </If>
    </TableViewport>
    <If when={m.loading()}><Loading /></If>
  </View>
}
export function pageLinks(current: number, count: number) {
  if (count <= 7) return Array.from({ length: count }, (_, i) => i + 1)
  const start = Math.max(2, Math.min(current - 2, count - 5))
  return [1, ...(start > 2 ? [-1] : []), ...Array.from({ length: 5 }, (_, i) => start + i),
    ...(start + 4 < count - 1 ? [-2] : []), count]
}
function Pager(p: { model: SkillState }) {
  const m = p.model
  const page = () => m.online().page()
  const count = () => Math.max(1, page().totalPages, Math.ceil(page().total / m.online().size()))
  const pages = () => pageLinks(page().currentPage, count())
  const jump = (n: number) => n === -1 ? Math.max(1, page().currentPage - 5) :
    n === -2 ? Math.min(count(), page().currentPage + 5) : n
  const go = (n: number) => { if (n >= 1 && n <= count() && !m.online().loading()) void m.browse(n) }
  return <View class="mt-3 flex-row items-center">
    <Text class="text-sm text-foreground mr-4">{label("total", { n: page().total })}</Text>
    <View class="w-32 mr-4">
      <ChoiceField id="hermes-size" fill dropdown value={String(m.online().size())} label={label("size", { n: m.online().size() })}
        items={[10, 20, 50].map(n => ({ value: String(n), title: label("size", { n }) }))}
        onChange={value => { m.online().size.set(Number(value)); void m.browse(1) }} />
    </View>
    <Button testID="hermes-prev" disabled={page().currentPage <= 1} class={link + " size-8"}
      onPress={() => go(page().currentPage - 1)}><Text class="text-base text-foreground">‹</Text></Button>
    <Each of={pages()} key={n => n}>{n =>
      <Button testID={"hermes-page-" + n()} class={link + " size-8"} onPress={() => go(jump(n()))}>
        <Text class={n() === page().currentPage ? "text-sm text-primary font-semibold" : "text-sm text-foreground"}>{n() < 0 ? "…" : n()}</Text>
      </Button>
    }</Each>
    <Button testID="hermes-next" disabled={page().currentPage >= count()} class={link + " size-8"}
      onPress={() => go(page().currentPage + 1)}><Text class="text-base text-foreground">›</Text></Button>
  </View>
}
export function OnlineRows(p: { model: SkillState }) {
  const m = p.model
  const rows = () => m.online().page().list
  const search = () => void m.browse(1, m.query().trim())
  return <View class="flex-1 min-h-0 p-5">
    <View class="flex-row gap-2 items-center mb-3">
      <View class="w-[300px]"><Search id="hermes-query" small placeholder={label("hermes.searchSkill")} value={m.query()}
        change={m.query.set} submit={search} /></View>
      <Button testID="hermes-search" class={primary + " h-6"} onPress={search}>
        <Text class="text-xs text-primary-foreground">{label("common.action.search")}</Text>
      </Button>
      <Button testID="hermes-clear" class={secondary + " h-6"} onPress={() => { m.query.set(""); search() }}>
        <Text class="text-xs text-foreground">{label("common.action.clear")}</Text>
      </Button>
    </View>
    <TableViewport min={770}>
      <View class={rowStyle}>
        <View class="w-[50px]" />
        <Cell head width="flex-[140]" text={label("common.label.name")} />
        <Cell head width="flex-[240]" text={label("common.label.description")} />
        <Cell head width="w-[120px]" text={label("common.label.source")} />
        <Cell head width="w-[120px]" text={label("hermes.trust")} />
        <Cell head center width="w-[100px]" text={label("common.label.action")} />
      </View>
      <Scroll class="flex-1 min-h-0">
        <Each of={rows()} key={r => r.num + "/" + r.name}>{(row, index) =>
          <View class={rowStyle}>
            <Cell width="w-[50px]" text={String(index() + 1)} />
            <Cell width="flex-[140]" text={row().name} />
            <Cell width="flex-[240]" text={row().description} />
            <Cell width="w-[120px]" text={row().source} />
            <Cell width="w-[120px]" text={row().trust} />
            <More model={m} row={row()} />
          </View>
        }</Each>
        <If when={!rows().length}><NoRows /></If>
      </Scroll>
    </TableViewport>
    <Pager model={m} />
    <If when={m.online().loading()}><Loading /></If>
  </View>
}
