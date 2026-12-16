import { Image, reduceMotion, Scroll, signal, Text, View } from "nsh"
import { Button, Menu, MenuItem, MenuSeparator } from "nsh/base"
import { Empty } from "./Empty"
import { link, Refresh } from "../../components/AiGateway/Controls"
import { panel, Segments } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { Dashboard } from "./Dashboard"
import { MachineDialog } from "./MachineDialog"
import { label } from "./lang"
import { running, type State } from "./State"
import type { Machine } from "./Wire"

function Spinner() {
  return <Image src={icon("Loading")} class={"size-3.5 tint-foreground" + (reduceMotion() ? "" : " animate-spin")} />
}

function Row(p: { state: State; row: Machine }) {
  const state = p.state
  const name = p.row.name
  const open = signal(false)
  const active = () => state.selected() === name
  const busy = () => state.busy(name)
  const action = () => running(p.row) ? "stop" : "start"
  const menuItem = "h-8 justify-center px-[15px] hover:bg-dropdown-focus focus:bg-dropdown-focus disabled:opacity-50"
  return <View class={"h-8 group w-full flex-row items-center relative px-2 py-1 rounded-md " +
    (active() ? "bg-gray-300 dark:bg-gray-700" : "hover:bg-gray-200 dark:hover:bg-gray-800")}>
    <Button testID={"podman-row-" + name} accessibilityLabel={name} accessibilityState={{ selected: active() }}
      class="h-6 flex-1 min-w-0 flex-row items-center gap-3 overflow-hidden focus-visible:outline"
      onPress={() => state.select(name)}>
      <Text class={"text-[13px] shrink " + (running(p.row) ? "text-green-500" : "text-foreground")}
        style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{name}</Text>
      <If when={running(p.row) || busy()}>
        <View class="size-5 shrink-0 items-center justify-center">
          <If when={running(p.row)} else={<Spinner />}>
            <Image src={icon("play")} class="size-[15px] tint-green-500" />
          </If>
        </View>
      </If>
    </Button>
    <View class="absolute right-2">
      <Menu open={open()} onOpenChange={event => open.set(event.open)} placement="bottom" align="center" offset={12}
        popupClass="rounded border border-border bg-popover dark:bg-editor shadow-md py-[5px]"
        trigger={<Button testID={"podman-menu-" + name} accessibilityLabel={label("common.label.action") + " " + name}
          class={"size-5 items-center justify-center p-0.5 rounded-sm hover:bg-slate-100 dark:hover:bg-slate-600 " +
            (active() ? "bg-gray-300 dark:bg-gray-700 " : "bg-gray-200 dark:bg-gray-800 ") +
            (open() ? "" : "opacity-0 group-hover:opacity-100 focus-visible:opacity-100")}>
          <Image src={icon("more1")} class="size-4 tint-foreground" />
        </Button>}>
        <MenuItem testID={"podman-machine-" + action()} disabled={busy()} class={menuItem}
          onSelect={() => void state.action(name, action())}>
          <Text class="text-sm text-dialog-foreground">{label("common.action." + action())}</Text>
        </MenuItem>
        <MenuItem testID="podman-machine-edit" disabled={busy()} class={menuItem} onSelect={() => void state.open(name)}>
          <Text class="text-sm text-dialog-foreground">{label("common.action.edit")}</Text>
        </MenuItem>
        <MenuSeparator class="my-1.5 h-px bg-border" />
        <MenuItem testID="podman-machine-delete" disabled={busy()} class={menuItem}
          onSelect={() => void state.action(name, "remove")}>
          <Text class="text-sm text-red-500">{label("common.action.delete")}</Text>
        </MenuItem>
      </Menu>
    </View>
  </View>
}

function Left(p: { state: State }) {
  const state = p.state
  return <View class="w-[240px] shrink-0 overflow-hidden rounded border border-border bg-card">
    <View class="h-[50px] shrink-0 flex-row items-center justify-between px-3 border-b border-border">
      <Text class="text-xs text-foreground">{label("podman.Machine")}</Text>
      <Button testID="podman-add" accessibilityLabel={label("common.action.add")} class={link + " size-5"}
        onPress={() => void state.open()}>
        <Image src={icon("Plus")} class="size-3.5 tint-foreground group-hover:tint-primary" />
      </Button>
    </View>
    <Scroll class="flex-1 min-h-0 overflow-hidden my-3 mx-2.5">
      {state.panels.detached()}
      <If when={!state.machines().length}><Empty small text={label("empty")} /></If>
      <Each of={state.machines()} key={m => m.name}>{row => <Row state={state} row={row()} />}</Each>
    </Scroll>
  </View>
}

function Right(p: { state: State; row: Machine }) {
  const state = p.state
  const name = p.row.name
  const busy = () => state.busy(name)
  const action = () => running(p.row) ? "stop" : "start"
  return <>
    <View class="min-h-[59px] shrink-0 flex-row items-center justify-between px-3 py-3.5 border-b border-border">
      <View class="flex-row flex-1 min-w-0 gap-7 items-center">
        <If when={busy()} else={
          <Button testID="podman-toggle" accessibilityLabel={label("common.action." + action())}
            class={link + " size-[21px]"} onPress={() => void state.action(name, action())}>
            <Image src={icon(running(p.row) ? "stop2" : "play")}
              class={"size-[21px] group-hover:tint-primary " + (running(p.row) ? "tint-success" : "tint-foreground")} />
          </Button>
        }>
          <View class="size-[21px] items-center justify-center"><Spinner /></View>
        </If>
        <Segments id="podman-machine-tabs" joined="small" onCard value={state.tab()} onChange={state.changeTab}
          items={[
            { value: "Dashboard", title: label("podman.Dashboard") }, { value: "Compose", title: "Compose" },
            { value: "Image", title: label("common.label.image") }, { value: "Container", title: label("podman.Container") },
          ]} />
      </View>
      <Refresh id="podman-machine-refresh" busy={busy()} disabled={state.panels.busy(state.tab(), name)}
        refresh={() => state.panels.refresh(state.tab(), p.row)} />
    </View>
    <View class="flex-1 min-h-0 min-w-0 overflow-hidden py-3 px-4">
      <If when={running(p.row)} else={<Empty text={label("podman.machineNeedRun")} />}>
        <Each of={[state.tab()]} key={value => value}>{entry => {
          const tab = entry()
          if (tab === "Dashboard") return <Dashboard row={p.row} />
          return state.panels.page(tab, p.row)
        }}</Each>
      </If>
    </View>
  </>
}

export function Machines(p: { state: State }) {
  const state = p.state
  return <View class="flex-1 min-h-0 min-w-0 flex-row overflow-hidden gap-3">
    <Left state={state} />
    <View class={panel}>
      <If when={!state.machine()}><View class="py-3 px-4"><Empty text={label("podman.machineIsEmpty")} /></View></If>
      <Each of={state.machines().filter(m => m.name === state.selected())} key={m => m.name}>
        {row => <Right state={state} row={row()} />}
      </Each>
    </View>
    {state.panels.overlays()}
    <If when={!!state.editor()}><MachineDialog state={state} /></If>
  </View>
}
