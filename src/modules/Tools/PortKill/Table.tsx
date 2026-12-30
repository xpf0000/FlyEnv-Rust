import { computed, Image, Scroll, Text, View } from "nsh"
import { Button, Checkbox } from "nsh/base"
import Right from "../../../../assets/icons/element-plus/ArrowRight.svg"
import Down from "../../../../assets/icons/element-plus/ArrowDown.svg"
import { t } from "../../../lang"
import { portRows, type PortController } from "./Controller"

const column = "flex-1 min-w-0 px-3"
const user = "w-[110px] shrink-0 px-3"
const header = "text-sm font-semibold text-helper-secondary"
const cell = "text-sm font-normal text-dialog-foreground select-text"
const row = "flex-row items-center border-b border-helper-choice-line min-h-[55px]"

export function PortCheck(p: {
  id: string; label: string; checked: boolean; mixed?: boolean; disabled?: boolean
  change(value: boolean): void; sudo?: boolean
}) {
  return <Checkbox testID={p.id} accessibilityLabel={p.label} checked={p.checked} disabled={p.disabled}
    indeterminate={p.mixed} onChange={({ checked }) => p.change(p.mixed ? true : checked === true)}
    class={(p.sudo ? "h-8 flex-row items-center gap-2" : "w-[55px] h-8 pl-3 items-start justify-center") +
      " shrink-0 focus-visible:outline disabled:opacity-50"}
    indicatorClass={"size-3.5 items-center justify-center rounded-sm border " +
      (p.checked || p.mixed ? "bg-primary border-primary" : "border-form-border bg-card")}
    indicator={<Text class="text-xs text-primary-foreground">{p.mixed ? "−" : p.checked ? "✓" : ""}</Text>}>
    <If when={!!p.sudo}><Text class={"text-sm font-medium " + (p.checked ? "text-primary" : "text-dialog-foreground")}>sudo</Text></If>
  </Checkbox>
}

export function Table(p: {owner: PortController; windows: boolean}) {
  const state = p.owner
  const items = computed(() => portRows(state.rows(), state.collapsed()))
  const nested = computed(() => items().some(entry => entry.branch))
  const selected = computed(() => new Set(state.selected()))
  const mixed = computed(() => new Set(state.mixed()))
  const toggle = (pid: number) => state.collapsed.update(ids =>
    ids.includes(pid) ? ids.filter(id => id !== pid) : [...ids, pid])
  const all = () => !!items().length && state.selected().length === portRows(state.rows(), []).length
  return <View testID="port-table" class="flex-1 min-h-0 mt-5 rounded-lg border border-form-border bg-card overflow-hidden">
    <View testID="port-header" class={row + " shrink-0"}>
      <PortCheck id="port-select-all" label={t("tools.selectAllProcesses")} checked={all()} mixed={!!state.selected().length && !all()}
        disabled={!state.hasRows()} change={check => state.select(null, check)} />
      <Text class={column + " " + header}>PID</Text>
      <If when={!p.windows}><Text class={user + " " + header}>User</Text></If>
      <Text class={column + " " + header}>COMMAND</Text>
    </View>
    <If when={state.hasRows()} else={<View class="flex-1 items-center justify-center">
      <Text testID="port-empty" class="text-sm text-helper-secondary">{t("empty")}</Text>
    </View>}>
      <Scroll testID="port-list" class="flex-1 min-h-0">
        <Each of={items()} key={item => item.item.pid}>
          {entry => {
            const pid = () => entry().item.pid
            return <View testID={"port-row-" + pid()} class={row + " hover:bg-muted"}>
              <PortCheck id={"port-select-" + pid()} label={String(pid())} checked={selected().has(pid())}
                mixed={mixed().has(pid())} change={check => state.select(pid(), check)} />
              <View class={column + " flex-row items-center overflow-hidden"}>
                <View class="shrink-0" style={{width: 16 * entry().depth}} />
                <If when={entry().branch} else={<If when={nested()}><View class="w-5" /></If>}>
                  <Button testID={"port-expand-" + pid()} accessibilityLabel={String(pid())}
                    class="w-5 h-8 shrink-0 items-center justify-center focus-visible:outline" onPress={() => toggle(pid())}>
                    <Image src={state.collapsed().includes(pid()) ? Right : Down} class="size-3 tint-dialog-foreground" />
                  </Button>
                </If>
                <Text class={cell}>{String(pid())}</Text>
              </View>
              <If when={!p.windows}><Text class={user + " " + cell}>{entry().item.user}</Text></If>
              <Text testID={"port-command-" + pid()} class={column + " py-[11px] " + cell} style={{ lineHeight: 32.2 }}>{entry().item.command}</Text>
            </View>
          }}
        </Each>
      </Scroll>
    </If>
  </View>
}
