// FlyEnv c39c72d plugins/frpc/render/{Proxies,ConfigList}.vue.
// Keep the original table minimums on narrow windows. Only the body scrolls
// vertically; the header and body share a single horizontal viewport.
import { cleanup, Image, List, reduceMotion, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button, Input } from "nsh/base"
import { button, confirm, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import type { Profiles, profileRemoval } from "./Controller"
import { CreateProfile, ProxyDrawer } from "./Drawers"
import { label, remote } from "./Form"
import type { ConfigRow, ProxyRow } from "./frpc/Wire"
import info from "./InfoFilled.svg"
import { tr, type Key } from "./lang"

const text = "text-sm text-foreground"
const heading = "text-sm font-semibold text-muted-foreground"
const line = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const profileColumns: [Key, number][] = [["configFile", 240], ["note", 180]]
const proxyColumns: [Key, number][] = [["name", 120], ["type", 120], ["localAddress", 150], ["remotePort", 112], ["domains", 200]]

function Table<T extends { name: string }>(p: {
  tall?(row: T): boolean; profiles?: boolean; rows: T[]; loading: boolean; disabled: boolean; open(): void
  cells(row: () => T, width: (index: number) => number): JSX.Element
  actions(row: () => T): JSX.Element
}) {
  const columns = p.profiles ? profileColumns : proxyColumns
  const add = p.profiles ? "newProfile" : "addProxy"
  const help = p.profiles ? "profileHelp" : "proxyHelp"
  const height = p.profiles ? 54.2 : 49.2
  const rowHeight = (row: T) => p.tall?.(row) ? 95.2 : height
  const actions = p.profiles ? 230 : 120
  const minimum = columns.reduce((total, [, width]) => total + width, actions)
  const width = signal(minimum)
  const offset = signal(0)
  const grid = () => Math.max(minimum, width())
  const cell = (index: number) => {
    const [key, size] = columns[index]
    if (key === "type") return size
    const extra = grid() - minimum
    return size + extra * size / (minimum - actions - (p.profiles ? 0 : 120))
  }
  const fixed = () => ({ width: actions, zIndex: 1, transform: [{ translateX: Math.min(0, width() + offset() - grid()) }] })
  return <View class="min-h-0 flex-1 pr-2 pb-5">
    <View class="flex-row items-center gap-2.5 mb-4">
      <Button class={button + " h-8 rounded border border-form-border bg-dialog px-[30px]"}
        testID={"frpc-" + add} disabled={p.disabled} onPress={p.open}>
        <Text class="text-sm text-dialog-foreground">{tr(add)}</Text>
      </Button>
      <Image src={info} class="size-3.5 opacity-60 tint-foreground" accessibilityLabel={tr(help)}
        tooltip={<Tip text={tr(help)} fileTool />} />
    </View>
    <View class="rounded-md overflow-hidden border border-border bg-card shrink min-h-0"
      style={{ height: 51.2 + (p.rows.length ? p.rows.reduce((sum, row) => sum + rowHeight(row), 0) : 60) }}
      onLayout={({ bounds }) => width.set(bounds.size.width - 2)}>
      <Scroll testID="frpc-table-scroll" horizontal bounces={false} class="min-h-0 flex-1"
        onScroll={e => offset.set(e.offset.x)}>
        <View class="h-full" style={{ width: grid() }}>
          <View class="h-[49.2px] flex-row items-center border-b border-border">
            <Each of={columns} key={column => column[0]}>
              {(column, index) => <Text class={heading + " px-3"} style={{ width: cell(index()) }}>{tr(column()[0])}</Text>}
            </Each>
            <View class="bg-card justify-center items-end self-stretch px-3" style={fixed()}>
              <Text class={heading}>{tr("actions")}</Text>
            </View>
          </View>
          <If when={!!p.rows.length} else={
            <View class="h-[60px] items-center justify-center" style={{ width: width() }}>
              <Text class="text-sm text-muted-foreground">{tr(p.profiles ? "noProfiles" : "noProxies")}</Text>
            </View>
          }>
            <List each={p.rows} keyExtractor={row => row.name} estimatedItemSize={height} class="flex-1 min-h-0">
              {row => <View class="group flex-row items-center border-b border-border hover:bg-muted" style={{ height: rowHeight(row()) }}>
                {p.cells(row, cell)}
                <View class="self-stretch bg-card group-hover:bg-muted flex-row items-center justify-end gap-3 px-3" style={fixed()}>
                  {p.actions(row)}
                </View>
              </View>}
            </List>
          </If>
        </View>
      </Scroll>
      <If when={p.loading}>
        <View testID="frpc-loading" class="absolute inset-0 items-center justify-center bg-white/90 dark:bg-black/80" accessibilityState={{ busy: true }}>
          <Image src={icon("Loading")} class={"size-10 tint-primary" + (reduceMotion() ? "" : " animate-spin")} />
        </View>
      </If>
    </View>
  </View>
}

function Action(p: { name: string; action: "edit" | "delete" | "activate"; disabled?: boolean; press(): void }) {
  const title = () => tr(p.action === "activate" ? "useAtStartup" : p.action)
  return <Button testID={"frpc-" + p.action + "-" + p.name} accessibilityLabel={title() + " " + p.name}
    disabled={p.disabled} class={button + " h-5 px-[3px]"} onPress={p.press}>
    <Text class={p.action === "delete" ? "text-sm text-error-label" : text}>{title()}</Text>
  </Button>
}

export function ConfigList(p: { model: Profiles; removal: ReturnType<typeof profileRemoval>; edit(name: string): void }) {
  const model = p.model
  const adding = signal(false)
  const draft = signal<{ name: string; value: string }>()
  let active = true
  cleanup(() => { active = false })
  void model.load("configs")
  function blur(row: ConfigRow) {
    const note = draft()
    if (!note || note.name !== row.name) return
    draft.set(undefined)
    if (note.value.trim() !== row.note) void model.note(row.name, note.value)
  }
  return <>
    <Table profiles rows={model.configs()} loading={model.loading.configs()} disabled={model.working()} open={() => adding.set(true)}
      cells={(row, width) => <>
        <View class="flex-row items-center px-3" style={{ width: width(0) }}>
          <Text class={text + " shrink"} style={line} tooltip={<Tip text={row().name} />}>{row().name}</Text>
          <If when={row().active}>
            <View class="ml-2 bg-success-alert border border-success-label/30 h-5 rounded px-1 justify-center">
              <Text class="text-xs text-success-label">{tr("startup")}</Text>
            </View>
          </If>
        </View>
        <View class="px-3" style={{ width: width(1) }}>
          <Input testID={"frpc-note-" + row().name} accessibilityLabel={tr("note") + " " + row().name}
            placeholder={tr("addNote")} disabled={model.working()} submitBehavior="blurAndSubmit"
            value={draft()?.name === row().name ? draft()!.value : row().note}
            onChange={({ value }) => draft.set({ name: row().name, value })} onBlur={() => blur(row())}
            class={text + " h-[37px] py-0.5 border-b border-transparent hover:border-white/20 focus:border-success placeholder:text-muted-foreground"} />
        </View>
      </>}
      actions={row => <>
        <Action action="activate" name={row().name} disabled={row().active || model.working()} press={() => void model.activate(row().name)} />
        <Action action="edit" name={row().name} press={() => p.edit(row().name)} />
        <Action action="delete" name={row().name} disabled={model.configs().length <= 1 || model.working() || p.removal.busy(row().name)}
          press={() => void p.removal.remove(model, row().name, () => active)} />
      </>} />
    <If when={adding()}><CreateProfile model={model} close={() => adding.set(false)} /></If>
  </>
}

function Cell(p: { value: string; width: number; faint?: boolean }) {
  return <Text class={text + " px-3" + (p.faint ? " opacity-40" : "")}
    style={{ width: p.width, ...line }} tooltip={<Tip text={p.value} />}>{p.value}</Text>
}

export function Proxies(p: { model: Profiles }) {
  const model = p.model
  const edit = signal<{ profile: string; row?: ProxyRow }>()
  let active = true
  cleanup(() => { active = false })
  void model.load("proxies")
  async function remove(name: string) {
    const profile = model.profile()
    if (await confirm(tr("confirmTitle"), tr("deleteProxy", { name })) && active) await model.removeProxy(profile, name)
  }
  return <>
    <Table tall={row => label(row.type).length > 12} rows={model.proxies()} loading={model.loading.proxies()} disabled={!model.profile() || model.working()}
      open={() => edit.set({ profile: model.profile() })}
      cells={(row, width) => <>
        <Cell value={row().name} width={width(0)} />
        <Text class={text + " px-3 leading-[23px]"} style={{ width: width(1), numberOfLines: 3 }}>{label(row().type)}</Text>
        <Cell value={row().localIP + ":" + row().localPort} width={width(2)} />
        <Cell value={remote(row().type) ? String(row().remotePort) : "-"} width={width(3)} />
        <Cell value={row().customDomains.join(", ") || "-"} width={width(4)} faint={!row().customDomains.length} />
      </>}
      actions={row => <>
        <Action action="edit" name={row().name} disabled={!row().editable || model.working()}
          press={() => edit.set({ profile: model.profile(), row: row() })} />
        <Action action="delete" name={row().name} disabled={model.working()} press={() => void remove(row().name)} />
      </>} />
    <If when={!!edit()}>
      <ProxyDrawer model={model} profile={edit()!.profile} row={edit()!.row} close={() => edit.set(undefined)} />
    </If>
  </>
}
