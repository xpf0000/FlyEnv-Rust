import { cleanup, Image, reduceMotion, signal, Text, View, type JSX, type ViewRef } from "nsh"
import { Button, HoverCard, Link, type HoverCardProps } from "nsh/base"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { Action } from "./Buttons"
import downloadIcon from "./qr-download.svg"

registerMessages("urlQr", {
  code: ["QR code for {url}", "{url} 的二维码"],
  keyboard: ["Press Down Arrow to show the QR code", "按向下箭头显示二维码"],
  save: ["Download QR code", "下载二维码"],
})

export function UrlQr(p: {
  url: string
  openUrl: () => void
  loadImage: () => Promise<string>
  saveImage: () => Promise<void>
  children: JSX.Element
}) {
  const open = signal(false)
  const image = signal("")
  const loading = signal(false)
  const failed = signal(false)
  const saving = signal(false)
  const arrow = signal({ left: 115, below: true })
  let positionGeneration = 0
  let available = true
  let keyboard = false
  let trigger: ViewRef | undefined
  let download: ViewRef | undefined
  cleanup(() => { available = false })

  const load = async () => {
    if (loading() || image()) return
    loading.set(true)
    failed.set(false)
    try {
      const src = await p.loadImage()
      if (available) image.set(src)
    } catch (error) {
      if (available) { failed.set(true); fail(error) }
    } finally {
      if (available) loading.set(false)
    }
  }
  const save = async () => {
    if (saving()) return
    saving.set(true)
    try {
      await p.saveImage()
    } catch (error) {
      if (available) fail(error)
    } finally {
      if (available) saving.set(false)
    }
  }
  const showFromKeyboard = () => {
    keyboard = true
    if (open()) download?.focus()
    else open.set(true)
  }
  const label = () => t("urlQr.code", { url: p.url })
  const animation = () => reduceMotion() ? "" : " transition-opacity duration-150 ease-out"
  const position: HoverCardProps["onPosition"] = ({ placement, bounds }) => {
    const generation = ++positionGeneration
    void trigger?.measure().then(frame => {
      if (!available || !open() || generation !== positionGeneration || !frame) return
      const center = frame.pagePosition.x + frame.bounds.size.width / 2 - bounds.origin.x
      arrow.set({ left: Math.max(0, Math.min(230, center - 17)), below: placement === "bottom" })
    })
  }

  return <View class="min-w-0 shrink" captureKeys={["ArrowDown"]}
    onKeyDown={event => { if (event.key === "ArrowDown") showFromKeyboard() }}>
    <HoverCard open={open()} openDelay={1000} placement="bottom" offset={12}
      popupClass={"w-[264px] rounded border border-border bg-popover p-[11px] shadow-md" + animation()}
      popupStartingClass={reduceMotion() ? undefined : "opacity-0"}
      popupEndingClass={reduceMotion() ? undefined : "opacity-0"}
      onPosition={position}
      onOpenChange={({ open: visible, reason }) => {
        if (reason === "triggerPress" || (keyboard && reason === "hover" && !visible)) return
        if (keyboard && reason === "cancel") trigger?.focus()
        if (!visible) keyboard = false
        open.set(visible)
      }}
      onOpen={() => { void load(); if (keyboard) download?.focus() }}
      trigger={
        <Link ref={value => { trigger = value }} class="min-w-0 shrink rounded focus-visible:ring-2 focus-visible:ring-ring"
          accessibilityLabel={p.url} accessibilityHint={t("urlQr.keyboard")} onPress={p.openUrl}>
          {p.children}
        </Link>
      }>
      <View class="relative items-center" accessibilityLabel={label()}>
        <View class={"pointer-events-none absolute size-2.5 rotate-45 bg-popover border-border " +
          (arrow().below ? "-top-[17px] border-l border-t" : "-bottom-[17px] border-b border-r")}
          style={{ left: arrow().left }} />
        <View class="w-full flex-row justify-end pt-[5px] pb-3">
          <Button ref={value => { download = value }} testID="url-qr-save" disabled={saving()}
            class="group size-[15px] items-center justify-center rounded focus-visible:ring-2 focus-visible:ring-ring"
            accessibilityLabel={t("urlQr.save")} onPress={() => void save()}>
            <Image src={downloadIcon} class="size-[15px] tint-foreground group-hover:tint-primary" />
          </Button>
        </View>
        <If when={!!image()} else={
          <View class="size-[240px] items-center justify-center">
            <If when={failed()} else={<Text class="text-xs text-muted-foreground">{t("loading")}</Text>}>
              <Action label={t("retry")} onPress={() => void load()} />
            </If>
          </View>
        }>
          <Image src={image()} testID="url-qr-image" class="size-[240px]" fadeDuration={0}
            accessibilityLabel={label()} onError={({ message }) => {
              image.set("")
              failed.set(true)
              fail(message)
            }} />
        </If>
      </View>
    </HoverCard>
  </View>
}
