import { cleanup, Image, platform, Text, View, type Signal, type ViewRef } from "nsh"
import { Button, Popover } from "nsh/base"
import { t } from "../../lang"
import { Tip } from "../UI"
import { icon } from "../UI/icons"
import { commands, inherited, loadCommands, togglePath } from "./Commands"
import type { InstallationAction, InstalledVersion } from "./Provider"

type Row = {
  module: string
  item: InstalledVersion
  suffix: string
  readOnly?: boolean
  inAppEnvironment(item: InstalledVersion): boolean
}

export function PathButton(p: Row & { summary: string }) {
  const loading = () => commands.pending().includes(p.item.bin)
  const selected = () => p.inAppEnvironment(p.item)
  const source = () => selected() ? "managed" : inherited(p.item) ? "inherited" : "add"
  return (
    <Button testID={"environment-" + p.suffix} disabled={p.readOnly || loading() || !p.module || !commands.state() || commands.unavailable()}
      accessibilityLabel={selected() ? t("commands.managed") : inherited(p.item) ? p.summary : t("commands.add")}
      tooltip={<Tip text={t("commands." + source())} fileTool />}
      onPress={() => void togglePath(p.module, p.item.bin, p.item.installDir)}
      class={"group size-8 items-center justify-center rounded focus-visible:outline" +
        (!loading() && source() === "add" ? " opacity-0 group-hover/installed:opacity-100 focus-visible:opacity-100" : "")}>
      <Image src={icon(loading() ? "icon_refresh" : "select")}
        class={"size-[17px] " + (loading() ? "animate-spin tint-muted-foreground" : selected()
          ? "tint-primary" : inherited(p.item) ? "tint-[#e6a23c]" : "tint-muted-foreground group-hover:tint-[#fdab1f]")} />
    </Button>
  )
}

export function CommandMenu(p: Row & {
  active: Signal<string>
  inlineBaseline?: boolean
  commandsFirst?: boolean
  actions?: InstallationAction[]
  open?: () => void
  details: () => void
  alias: () => void
}) {
  const bin = p.item.bin
  const busy = () => commands.pending().includes(bin)
  const visible = () => p.active() === bin
  let first: ViewRef | undefined
  let pressed = false
  let timer: ReturnType<typeof setTimeout> | undefined
  const clear = () => clearTimeout(timer)
  const close = () => {
    clear()
    pressed = false
    if (visible()) p.active.set("")
  }
  cleanup(close)
  const show = () => {
    p.active.set(bin)
    void loadCommands()
  }
  const enter = () => {
    clear()
    if (visible()) return
    const previous = p.active()
    timer = setTimeout(() => {
      if (p.active() && p.active() !== previous) return
      pressed = false
      show()
    }, 180)
  }
  const leave = () => {
    clear()
    if (!pressed) timer = setTimeout(close, 220)
  }
  const style = "h-[35.6px] flex-row items-center gap-3 px-[15px] hover:bg-[#466c99]/50 dark:hover:bg-[#4f5269] focus-visible:bg-[#466c99]/50"
  const actions = () => (
    <Each of={p.actions ?? []} key={action => action.id}>
      {action => (
        <Button testID={action().id + "-" + p.suffix} accessibilityLabel={action().label}
          disabled={action().disabled} class={style + " disabled:opacity-50"}
          onPress={() => {
            const selected = action()
            close()
            selected.run()
          }}>
          <Image src={icon(action().icon)} class="size-[17px] tint-primary-foreground" />
          <Text class="text-sm text-primary-foreground">{action().label}</Text>
        </Button>
      )}
    </Each>
  )
  return (
    <Popover open={visible()} placement="left" align="start" offset={p.inlineBaseline ? 12 : 13} margin={10}
      onOpenChange={({open, reason}) => {
        if (p.actions && open) {
          clear()
          pressed = true
          show()
          return
        }
        close()
        if (!p.actions && reason === "triggerPress") p.details()
      }}
      onOpen={() => { if (pressed) first?.focus() }}
      popupClass="rounded shadow-md bg-[#91a8c4] dark:bg-[#3f4358]"
      trigger={
        <Button testID={"details-" + p.suffix}
          accessibilityLabel={p.actions ? t("action") + " · " + p.item.installDir : t("details")}
          hasPopup={!!p.actions} expanded={p.actions ? visible() : undefined}
          class={(p.actions ? "size-7" : "w-7 h-[23px]") + (p.inlineBaseline ? " mr-0.5 mt-[3px]" : "") +
            " items-center justify-center rounded focus-visible:outline"}
          onMouseEnter={enter} onMouseLeave={leave}>
          <Image src={icon("more1")} class={visible() ? "size-[22px] tint-[#fdab1f]" : "size-[22px] tint-foreground"} />
        </Button>
      }>
      <View class={p.actions ? "min-w-[150px]" : "w-[150px]"} onMouseEnter={clear} onMouseLeave={leave}>
        <If when={!p.commandsFirst && !!p.actions && !!p.open}>
          <Button testID={"command-open-" + p.suffix} accessibilityLabel={t("serviceTable.menuOpen")}
            ref={view => { first = view }}
            onPress={() => { close(); p.open?.() }} class={style}>
            <Image src={icon("folder")} class="size-[17px] tint-primary-foreground" />
            <Text class="text-sm text-primary-foreground">{t("serviceTable.menuOpen")}</Text>
          </Button>
        </If>
        {!p.commandsFirst && actions()}
        <Button testID={"command-path-" + p.suffix} accessibilityLabel={t("commands.add")}
          ref={view => { if (p.commandsFirst) first = view }}
          onPress={() => void togglePath(p.module, bin, p.item.installDir)} disabled={p.readOnly || busy() || !commands.state() || commands.unavailable()} class={style}>
          <Image src={icon(busy() ? "icon_refresh" : "select")}
            class={"size-[17px] " + (busy() ? "animate-spin tint-white" : p.inAppEnvironment(p.item) ? "tint-primary" : p.commandsFirst && inherited(p.item) ? "tint-success" : "tint-white/60")} />
          <Text class="text-sm text-white">{t("commands.add")}</Text>
        </Button>
        <Button testID={"command-alias-" + p.suffix} accessibilityLabel={t("commands.alias")}
          disabled={p.readOnly || !commands.state() || (platform.os !== "windows" && commands.unavailable())} onPress={() => { close(); p.alias() }} class={style}>
          <Image src={icon("aliase")} class="size-[17px] tint-white" />
          <Text class="text-sm text-white">{t("commands.alias")}</Text>
        </Button>
        {p.commandsFirst && actions()}
      </View>
    </Popover>
  )
}
