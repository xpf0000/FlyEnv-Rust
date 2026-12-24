import { Image, openUrl, reduceMotion, Scroll, signal, Text, View } from "nsh"
import { Button, Dialog } from "nsh/base"
import { HttpServeDrop } from "flyenv-native"
import { Action, button, Empty } from "../../components/UI"
import { UrlQr } from "../../components/UI/UrlQr"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { httpText } from "./lang"
import type { LinkTarget, ServedDirectory } from "./Wire"
import playIcon from "../../../assets/icons/play.svg"
import removeIcon from "../../../assets/icons/delete.svg"
import stopIcon from "../../../assets/icons/stop2.svg"
import closeIcon from "../../../assets/icons/close.svg"
import uploadIcon from "./upload.svg"
import warningIcon from "./warning.svg"

export interface ListProps {
  rows?: ServedDirectory[]
  loading: boolean
  choosing: boolean
  working: ReadonlySet<string>
  choose: () => void
  retry: () => void
  dropped: (error?: string | null) => void
  start: (path: string) => void
  stop: (path: string) => void
  remove: (path: string) => void
  openDirectory: (path: string) => void
  loadQr: (target: LinkTarget) => Promise<string>
  saveQr: (target: LinkTarget) => Promise<void>
}

type RowCommands = Pick<ListProps, "start" | "stop" | "remove" | "openDirectory" | "loadQr" | "saveQr">
const outlineFocus = "rounded focus-visible:ring-2 focus-visible:ring-ring"
const ellipsis = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const cardText = "text-[15px] leading-[26px]"
const actionButton = "group size-[21px] shrink-0 items-center justify-center active:opacity-75 disabled:opacity-45 " + outlineFocus

function Directory(p: { row: ServedDirectory; working: boolean; commands: RowCommands }) {
  const path = () => p.row.path
  const running = () => p.row.run
  return <View testID={"http-serve-card-" + encodeURIComponent(path())}
    class="h-[120px] shrink-0 flex-row items-center justify-between rounded-lg bg-form-panel px-10">
    <View class="h-full min-w-0 flex-1 justify-center gap-2.5 overflow-hidden pr-10">
      <View class="min-w-0 flex-row items-center">
        <Text class={cardText + " mr-5 shrink-0 text-foreground"} style={ellipsis}>{t("path") + ":"}</Text>
        <Button testID="http-serve-folder" class={"group min-w-0 shrink " + outlineFocus}
          accessibilityLabel={path()} onPress={() => p.commands.openDirectory(path())}>
          <Text class={cardText + " shrink text-foreground group-hover:text-primary dark:group-hover:text-warning"}
            style={ellipsis}>{path()}</Text>
        </Button>
      </View>
      <View class="min-w-0 flex-row items-center">
        <Text class={cardText + " mr-5 shrink-0 text-foreground"} style={ellipsis}>{httpText("links") + ":"}</Text>
        <If when={p.row.host === null}>
          <Text class={cardText + " text-foreground"} style={ellipsis}>{httpText("none")}</Text>
        </If>
        <Each of={p.row.host ?? []} key={(url, index) => index + ":" + url}>{url =>
          <View class="mr-5 min-w-0 shrink">
            <UrlQr url={url()} openUrl={() => {
              if (p.row.host?.includes(url())) void openUrl(url()).catch(fail)
            }} loadImage={() => p.commands.loadQr({ path: path(), url: url() })}
            saveImage={() => p.commands.saveQr({ path: path(), url: url() })}>
              <Text class={cardText + " shrink text-primary"} style={ellipsis}>{url()}</Text>
            </UrlQr>
          </View>
        }</Each>
      </View>
    </View>
    <View class="shrink-0 flex-row items-center gap-[30px]">
      <Button testID={running() ? "http-serve-stop" : "http-serve-start"}
        accessibilityLabel={t(running() ? "stop" : "start")} accessibilityValue={{ text: path() }}
        class={actionButton} disabled={p.working}
        onPress={() => running() ? p.commands.stop(path()) : p.commands.start(path())}>
        <Image src={running() ? stopIcon : playIcon} class={"size-[21px] group-hover:tint-warning " +
          (running() ? "tint-success" : "tint-foreground")} />
      </Button>
      <Button testID="http-serve-remove" accessibilityLabel={httpText("remove")} accessibilityValue={{ text: path() }}
        class={actionButton} disabled={p.working} onPress={() => p.commands.remove(path())}>
        <Image src={removeIcon} class="size-[21px] tint-foreground group-hover:tint-warning" />
      </Button>
    </View>
  </View>
}

function RemoveConfirmation(p: { open: boolean; accept: () => void; cancel: () => void }) {
  const controls = [
    { id: "cancel", label: () => t("cancel"), press: p.cancel },
    { id: "accept", label: () => httpText("ok"), press: p.accept },
  ]
  return <Dialog open={p.open} role="alertdialog"
    animation={reduceMotion() ? "none" : "fade"} closeOnBackdropPress={false}
    onOpenChange={({ open }) => { if (!open) p.cancel() }}
    accessibilityLabel={httpText("warning")} accessibilityDescription={httpText("areYouSure")}
    backdropClass="bg-black/50" class="m-auto" style={{ width: 420 }}>
    <View testID="http-serve-remove-confirm"
      class="w-[420px] rounded bg-white dark:bg-[#32364a] dark:border dark:border-[#32364a] p-3 shadow-lg">
      <View class="flex-row items-center justify-between">
        <Text class="text-lg leading-[24px] text-dialog-foreground">{httpText("warning")}</Text>
        <Button accessibilityLabel={t("close")} class="group size-6 items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring"
          onPress={p.cancel}>
          <Image src={closeIcon} class="size-4 tint-dialog-foreground dark:tint-white/70 group-hover:tint-primary" />
        </Button>
      </View>
      <View class="h-10 flex-row items-center gap-3">
        <Image src={warningIcon} class="size-6 tint-brew-warning" />
        <Text class="text-sm text-dialog-foreground dark:text-white/70">{httpText("areYouSure")}</Text>
      </View>
      <View class="flex-row justify-end gap-3 pt-1">
        <Each of={controls} key={control => control.id}>{control => {
          const primary = () => control().id === "accept"
          return <Button testID={"http-serve-remove-" + control().id}
            accessibilityLabel={control().label()} onPress={control().press}
            class={button + " h-8 px-[15px] border " +
              (primary() ? "border-primary bg-primary hover:bg-primary-hover" : "border-border bg-card")}>
            <Text class={primary() ? "text-sm text-primary-foreground" : "text-sm text-foreground"}>
              {control().label()}
            </Text>
          </Button>
        }}</Each>
      </View>
    </View>
  </Dialog>
}

export function List(p: ListProps) {
  const drag = signal(false)
  const target = signal("")
  const accept = () => {
    const path = target()
    target.set("")
    if (p.rows?.some(row => row.path === path)) p.remove(path)
  }
  const commands: RowCommands = {
    start: path => p.start(path), stop: path => p.stop(path), remove: path => target.set(path),
    openDirectory: path => p.openDirectory(path), loadQr: link => p.loadQr(link), saveQr: link => p.saveQr(link),
  }

  return <>
    <HttpServeDrop testID="http-serve-drop" class="min-h-0 min-w-0 flex-1 overflow-hidden px-[18px] py-5"
      onHighlight={({ dragging }) => drag.set(dragging)} onSettled={({ error }) => p.dropped(error)}>
      <If when={p.rows !== undefined} else={
        <View class="flex-1 justify-center">
          <If when={p.loading} else={<Empty label={t("operationFailed")} action={
            <Action label={t("retry")} onPress={p.retry} />
          } />}>
            <Empty label={t("loading")} />
          </If>
        </View>
      }>
        <If when={p.rows?.length === 0} else={
          <Scroll testID="http-serve-scroll" class="min-h-0 flex-1">
            <View class="gap-[30px] pb-[30px]">
              <Each of={p.rows ?? []} key={row => row.path}>{row =>
                <Directory row={row()} working={p.working.has(row().path)} commands={commands} />
              }</Each>
            </View>
          </Scroll>
        }>
          <Button testID="http-serve-empty" class="flex-1 items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring"
            disabled={p.choosing} accessibilityLabel={httpText("empty")} onPress={p.choose}>
            <View testID="http-serve-drop-well"
              class={"h-[70%] w-[70%] items-center justify-center gap-5 rounded-[10px] border-2 border-dashed " +
              (drag() ? "border-[#fdab1f]" : "border-[#ccc]") + (reduceMotion() ? "" : " transition-colors duration-150")}>
              <Image src={uploadIcon} style={{ objectFit: "contain" }}
                class={"size-[100px] " + (drag() ? "tint-[#fdab1f]" : "tint-foreground")} />
              <Text class="text-center text-sm leading-[24px] text-foreground">{httpText("empty")}</Text>
            </View>
          </Button>
        </If>
      </If>
    </HttpServeDrop>
    <RemoveConfirmation open={!!target()} accept={accept} cancel={() => target.set("")} />
  </>
}
