import { Clipboard, Image, List, signal, Text, View, windowSize } from "nsh"
import { Button, Checkbox, Input, Popover } from "nsh/base"
import { button, Glyph, Tip } from "../../components/UI"
import copyIcon from "../../../assets/icons/element-plus/CopyDocument.svg"
import showIcon from "../../../assets/icons/element-plus/View.svg"
import hideIcon from "../../../assets/icons/element-plus/Hide.svg"
import { notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Row } from "./Management"
import { tr } from "./lang"

function Selection(p: { id: string; label: string; checked: boolean; disabled: boolean; onChange(value: boolean): void }) {
  return <Checkbox testID={p.id} accessibilityLabel={p.label} checked={p.checked} disabled={p.disabled}
    class="size-8 items-center justify-center disabled:opacity-50 focus-visible:outline"
    indicatorClass="size-3.5 rounded-sm border border-input items-center justify-center checked:bg-primary checked:border-primary"
    indicator={<Text class="text-xs text-primary-foreground">{p.checked ? "✓" : ""}</Text>}
    onChange={({ checked }) => p.onChange(checked === true)} />
}

async function copy(value: string) {
  const failed = await Clipboard.writeText(value) === "failed"
  notify(failed ? "clipboardError" : "mysqlManage.copied", undefined, failed)
}

export function ManageTable(p: {
  rows: Row[]
  selected: string[]
  select(names: string[]): void
  locked: boolean
  version: number
  edit(mode: "save" | "reset", user: string): void
  saveMark(row: Row, mark: string): void
  password(user: string, receive: (value: string) => void): void
}) {
  const width = () => Math.min(200, Math.floor((windowSize().width * .85 - 322) / 3))
  const secretWidth = () => Math.min(240, Math.max(176, width() + 40))
  const menu = signal("")
  const heading = "text-sm font-semibold text-muted-foreground"
  const action = () => width() < 150 ? 68 : 100
  function Cell(c: { value: string }) {
    return <View style={{ width: width() }} class="px-2">
      <Button class="h-8 justify-center focus-visible:outline" accessibilityLabel={t("copy") + " " + c.value}
        tooltip={<Tip text={c.value} />} onPress={() => void copy(c.value)}>
        <Text class="text-sm text-foreground hover:text-warning" style={{ numberOfLines: 1 }}>{c.value}</Text>
      </Button>
    </View>
  }
  function RecordLine(r: { item: Row }) {
    const revealed = signal(""), draft = signal(r.item.mark)
    const db = () => r.item.database
    const save = () => { if (draft() !== r.item.mark && !p.locked) p.saveMark(r.item, draft()) }
    const edit = (mode: "save" | "reset") => { menu.set(""); p.edit(mode, r.item.user) }
    return <View class="h-[49px] flex-row items-center border-b border-border hover:bg-muted">
      <View class="w-[55px] items-center">
        <Selection id={"mysql-select-" + db()} label={db()} checked={p.selected.includes(db())} disabled={p.locked}
          onChange={value => p.select(value ? [...p.selected, db()] : p.selected.filter(n => n !== db()))} />
      </View>
      <Cell value={db()} /><Cell value={r.item.user} />
      <View style={{ width: secretWidth() }} class="flex-row px-2 items-center">
        <If when={r.item.hasPassword}>
          <Button class="flex-1 min-w-0 h-8 justify-center" disabled={!revealed()} accessibilityLabel={t("copy")}
            onPress={() => void copy(revealed())}>
            <Text class="text-sm text-foreground" style={{ numberOfLines: 1 }}>{revealed() || "*********"}</Text>
          </Button>
          <Button class={button + " size-7"} testID={"mysql-show-" + db()} disabled={p.locked}
            accessibilityLabel={tr(revealed() ? "hide" : "show")}
            onPress={() => revealed() ? revealed.set("") : p.password(r.item.user, revealed.set)}>
            <Image src={revealed() ? hideIcon : showIcon} class="size-4 tint-foreground" />
          </Button>
          <Button class={button + " size-7"} testID={"mysql-copy-" + db()} disabled={p.locked}
            accessibilityLabel={t("copy")} onPress={() => p.password(r.item.user, value => void copy(value))}>
            <Image src={copyIcon} class="size-4 tint-foreground" />
          </Button>
        </If>
      </View>
      <Input testID={"mysql-mark-" + db()} class="flex-1 min-w-0 h-8 px-2 border border-transparent rounded hover:border-input focus:border-primary text-sm text-foreground"
        accessibilityLabel={tr("mark")} disabled={p.locked} value={draft()} onChange={e => draft.set(e.value)} onSubmit={save} onBlur={save} />
      <View style={{ width: action() }} class="items-center">
        <Popover placement="bottom" open={menu() === db()} onOpenChange={({ open }) => menu.set(open ? db() : "")}
          popupClass="bg-popover rounded border border-border shadow-md p-1"
          trigger={<Button testID={"mysql-menu-" + db()} disabled={p.locked} class={button + " size-8"} accessibilityLabel={t("action")}>
            <Glyph name="more1" size={22} />
          </Button>}>
          <Button class={button + " h-8 px-3"} onPress={() => edit("save")}><Text class="text-sm text-foreground">{tr("save")}</Text></Button>
          <Button class={button + " h-8 px-3"} onPress={() => edit("reset")}><Text class="text-sm text-foreground">{tr("reset")}</Text></Button>
        </Popover>
      </View>
    </View>
  }
  return <>
    <View class="h-10 flex-row items-center border-b border-border">
      <View class="w-[55px] items-center"><Selection id="mysql-select-all" label={tr("all")} disabled={p.locked || !p.rows.length}
        checked={!!p.rows.length && p.selected.length === p.rows.length} onChange={yes => p.select(yes ? p.rows.map(row => row.database) : [])} /></View>
      <Text style={{ width: width() }} class={heading + " px-2"}>{tr("name")}</Text>
      <Text style={{ width: width() }} class={heading + " px-2"}>{tr("user")}</Text>
      <Text style={{ width: secretWidth() }} class={heading + " px-2"}>{tr("password")}</Text>
      <Text class={heading + " flex-1 px-2"}>{tr("mark")}</Text>
      <Text style={{ width: action() }} class={heading + " text-center"}>{t("action")}</Text>
    </View>
    <If when={!!p.rows.length} else={<Text class="mt-6 text-center text-muted-foreground">{tr("empty")}</Text>}>
      <List class="flex-1 min-h-0" each={p.rows} keyExtractor={row => p.version + ":" + row.database} estimatedItemSize={49}>
        {row => <RecordLine item={row()} />}
      </List>
    </If>
  </>
}
