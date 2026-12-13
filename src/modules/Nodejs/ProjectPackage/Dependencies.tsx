import { Image, openUrl, reduceMotion, signal, Text, View } from "nsh"
import { Button, Checkbox, Popover } from "nsh/base"
import { Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import { text, type PackageState } from "./State"
import { card, header, headText, rowClass, bodyText, linkText, NoData } from "./Table"

const small = "h-6 flex-row items-center gap-1 px-[11px] border border-border hover:bg-accent disabled:opacity-50"
function Label(p: { busy: boolean; title: string }) {
  return <>
    <If when={p.busy}><Image src={icon("icon_refresh")}
      class={"size-3 tint-muted-foreground" + (reduceMotion() ? "" : " animate-spin")} /></If>
    <Text class="text-xs text-dialog-foreground">{p.title}</Text>
  </>
}
function UpdateButton(p: { state: PackageState }) {
  const show = signal(false)
  const state = p.state
  return <Popover placement="bottom" offset={12} open={show() && !state.updateDisabled()}
    onOpenChange={({open}) => show.set(open && !state.updateDisabled())}
    popupClass="w-[150px] rounded border border-border bg-popover p-3 shadow-md"
    trigger={<Button testID="package-update" accessibilityLabel={text("update")} disabled={state.updateDisabled()}
      class={small + " rounded-r border-l-0"}>
      <Label busy={state.updating()} title={text("update")} />
    </Button>}>
    <View class="gap-2">
      <View class="flex-row items-center gap-1">
        <Image src={icon("QuestionFilled")} class="size-[14px] tint-brew-warning" />
        <Text class="flex-1 text-sm text-popover-foreground" style={{lineHeight: 22}}>{text("confirm")}</Text>
      </View>
      <View class="flex-row justify-end gap-2">
        <Button testID="package-cancel" class="h-6 justify-center px-1" onPress={() => show.set(false)}>
          <Text class="text-xs text-popover-foreground">{text("no")}</Text>
        </Button>
        <Button testID="package-confirm" disabled={!show() || state.updateDisabled()}
          class="h-6 rounded bg-primary justify-center px-3" onPress={() => {
            show.set(false)
            void state.doUpdate()
          }}><Text class="text-xs text-primary-foreground">{text("yes")}</Text>
        </Button>
      </View>
    </View>
  </Popover>
}

function Selection(p: {
  id: string; label: string; disabled: boolean; checked: boolean; partial?: boolean; select: (checked: boolean) => void
}) {
  return <View class="w-[55px] px-3 items-start">
    <Checkbox testID={p.id} accessibilityLabel={p.label} checked={p.checked} indeterminate={p.partial}
      disabled={p.disabled} onChange={({checked}) => p.select(checked)}
      class="justify-center h-6 focus-visible:outline"
      indicatorClass="size-3.5 rounded-sm items-center justify-center border border-input checked:bg-primary checked:border-primary indeterminate:bg-primary disabled:bg-muted"
      indicator={<Text class="text-xs text-primary-foreground">{p.partial ? "−" : p.checked ? "✓" : ""}</Text>} />
  </View>
}

function Version(p: { value: string; color?: string }) {
  return <View class="min-w-0 flex-1 px-3" tooltip={p.value ? <Tip fileTool text={p.value} /> : undefined}>
    <Text class={p.color ? "text-sm " + p.color : bodyText} style={{numberOfLines: 1}}>{p.value}</Text>
  </View>
}

function openPackage(name: string, report: (error: unknown) => void) {
  const path = name.split("/").map(part => encodeURIComponent(part).replace(/^%40/, "@")).join("/")
  void openUrl("https://www.npmjs.com/package/" + path).catch(report)
}

// Nodejs/projects/dependencies/index.vue
export function Dependencies(p: { state: PackageState }) {
  const state = p.state
  const count = () => state.updateDict().size
  return <View class={card}>
    <View class={header}>
      <Text class="text-base text-foreground">dependencies</Text>
      <View class="flex-row">
        <Button class={small + " rounded-l"} testID="package-check" accessibilityLabel={text("check")}
          disabled={state.busy() || !state.data()?.exists} onPress={() => void state.doCheck()}>
          <Label busy={state.checking()} title={text("check")} />
        </Button>
        <UpdateButton state={state} />
      </View>
    </View>
    <View class="p-5">
      <View class={rowClass}>
        <Selection id="package-select-all" label={text("selectAll")} disabled={state.busy() || !count()}
          checked={!!count() && state.selected().size === count()} select={state.selectAll}
          partial={!!state.selected().size && state.selected().size < count()} />
        <Text class={headText + " flex-1"} style={{numberOfLines: 1}}>Package Name</Text>
        <Text class={headText + " w-[140px] text-center"}>Is Dev</Text>
        <Text class={headText + " flex-1"} style={{numberOfLines: 1}}>Current Version</Text>
        <Text class={headText + " flex-1"} style={{numberOfLines: 1}}>Latest Version</Text>
      </View>
      <If when={state.dependencies().length} else={<NoData />}>
        <Each of={state.dependencies()} key={row => row.key}>{row =>
          <View class={rowClass + " hover:bg-dropdown-focus"}>
            <Selection id={"package-select-" + encodeURIComponent(row().key)} label={row().name}
              disabled={state.busy() || !state.updateDict().has(row().key)} checked={state.selected().has(row().key)}
              select={checked => state.select(row().key, checked)} />
            <Button class="group min-w-0 flex-1 px-3 items-start" tooltip={<Tip fileTool text={row().name} />}
              onPress={() => openPackage(row().name, state.report)}>
              <Text class={linkText} style={{numberOfLines: 1}}>{row().name}</Text>
            </Button>
            <View class="w-[140px] items-center">
              <If when={row().isDev}><Image src={icon("Check")} class="size-[17px] tint-dialog-foreground" accessibilityLabel="Is Dev" /></If>
            </View>
            <Version value={row().currentVersion} color={state.updateDict().has(row().key) ? "text-red-500" : ""} />
            <Version value={state.updateDict().get(row().key)?.latest ?? ""} color="text-green-500" />
          </View>
        }</Each>
      </If>
    </View>
  </View>
}
