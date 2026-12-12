import { cleanup, Image, Text, View, type Signal } from "nsh"
import { Button, Popover } from "nsh/base"
import { t } from "../../lang"
import { Tip } from "../UI"
import { icon } from "../UI/icons"
import { commands, loadCommands, managed, togglePath } from "./Commands"
import type { InstalledVersion } from "./Provider"

type Row = { module: string; item: InstalledVersion; suffix: string }

export function PathButton(p: Row & { summary: string }) {
  const loading = () => commands.pending().includes(p.item.bin)
  const selected = () => managed(p.item.bin)
  const source = () => selected() ? "managed" : p.item.inEnvironment ? "inherited" : "add"
  return (
    <Button testID={"environment-" + p.suffix} disabled={loading() || !p.module || !commands.state() || commands.unavailable()}
      accessibilityLabel={selected() ? t("commands.managed") : p.item.inEnvironment ? p.summary : t("commands.add")}
      tooltip={<Tip text={t("commands." + source())} fileTool />}
      onPress={() => void togglePath(p.module, p.item.bin)}
      class={"group size-8 items-center justify-center rounded focus-visible:outline" +
        (!loading() && source() === "add" ? " opacity-0 group-hover/installed:opacity-100 focus-visible:opacity-100" : "")}>
      <Image src={icon(loading() ? "icon_refresh" : "select")}
        class={"size-[17px] " + (loading() ? "animate-spin tint-muted-foreground" : selected()
          ? "tint-primary" : p.item.inEnvironment ? "tint-[#e6a23c]" : "tint-muted-foreground group-hover:tint-[#fdab1f]")} />
    </Button>
  )
}

export function CommandMenu(p: Row & {
  active: Signal<string>
  details: () => void
  alias: () => void
}) {
  const bin = p.item.bin
  const busy = () => commands.pending().includes(bin)
  const visible = () => p.active() === bin
  let timer: ReturnType<typeof setTimeout> | undefined
  const clear = () => clearTimeout(timer)
  const close = () => {
    clear()
    if (visible()) p.active.set("")
  }
  cleanup(close)
  const enter = () => {
    clear()
    const previous = p.active()
    timer = setTimeout(() => {
      if (p.active() && p.active() !== previous) return
      p.active.set(bin)
      void loadCommands()
    }, 180)
  }
  const leave = () => {
    clear()
    timer = setTimeout(close, 220)
  }
  const style = "h-[35.6px] flex-row items-center gap-3 px-[15px] hover:bg-[#466c99]/50 dark:hover:bg-[#4f5269] focus-visible:bg-[#466c99]/50"
  return (
    <Popover open={visible()} placement="left" align="start" offset={13} margin={10}
      onOpenChange={({reason}) => {
        close()
        if (reason === "triggerPress") p.details()
      }}
      popupClass="rounded shadow-md bg-[#91a8c4] dark:bg-[#3f4358]"
      trigger={
        <Button testID={"details-" + p.suffix} accessibilityLabel={t("details")}
          class="w-7 h-[23px] items-center justify-center rounded focus-visible:outline"
          onMouseEnter={enter} onMouseLeave={leave}>
          <Image src={icon("more1")} class={visible() ? "size-[22px] tint-[#fdab1f]" : "size-[22px] tint-foreground"} />
        </Button>
      }>
      <View class="w-[150px]" onMouseEnter={clear} onMouseLeave={leave}>
        <Button testID={"command-path-" + p.suffix} accessibilityLabel={t("commands.add")}
          onPress={() => void togglePath(p.module, bin)} disabled={busy() || !commands.state() || commands.unavailable()} class={style}>
          <Image src={icon(busy() ? "icon_refresh" : "select")}
            class={"size-[17px] " + (busy() ? "animate-spin tint-white" : managed(bin) ? "tint-primary" : "tint-white/60")} />
          <Text class="text-sm text-white">{t("commands.add")}</Text>
        </Button>
        <Button testID={"command-alias-" + p.suffix} accessibilityLabel={t("commands.alias")}
          disabled={!commands.state() || commands.unavailable()} onPress={() => { close(); p.alias() }} class={style}>
          <Image src={icon("aliase")} class="size-[17px] tint-white" />
          <Text class="text-sm text-white">{t("commands.alias")}</Text>
        </Button>
      </View>
    </Popover>
  )
}
