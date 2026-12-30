import { cleanup, Image, reduceMotion, Text, View, windowSize } from "nsh"
import { Button, Dialog, Terminal } from "nsh/base"
import Close from "../../../../assets/icons/element-plus/Close.svg"
import Warning from "../../../../assets/icons/element-plus/WarningFilled.svg"
import { MessageLayer } from "../../../components/UI/MessageLayer"
import { terminalFamily } from "../../../store/Editor"
import { t } from "../../../lang"
import { toolText as tr } from "../lang"
import type { SudoKill } from "./Sudo"

function Action(p: {id: string; primary?: boolean; disabled?: boolean; press(): void}) {
  const text = () => p.primary ? tr("confirm") : t("cancel")
  return <Button testID={p.id} accessibilityLabel={text()} disabled={p.disabled} onPress={p.press}
    class={"group h-8 items-center justify-center rounded border px-[15px] focus-visible:ring-2 focus-visible:ring-ring " +
      (p.primary ? "bg-primary border-primary hover:bg-primary-hover" : "bg-dialog border-form-border hover:bg-helper-button-hover hover:border-helper-button-edge")}>
    <Text class={"text-sm font-medium " + (p.primary ? "text-primary-foreground" : "text-dialog-foreground group-hover:text-primary")}>{text()}</Text>
  </Button>
}

function Dismiss(p: {id: string; terminal?: boolean; press(): void}) {
  return <Button testID={p.id} accessibilityLabel={t("close")} onPress={p.press}
    class={"absolute items-center justify-center group " + (p.terminal ? "-top-4 -right-4 size-12" : "-top-3 -right-3 size-10")}>
    <Image src={Close} class="size-3 tint-disabled group-hover:tint-primary" />
  </Button>
}

export function WarningDialog(p: {all: boolean; decide(accepted: boolean): void}) {
  const cancel = () => p.decide(false)
  const message = () => tr(p.all ? "killAllProcessConfirm" : "killProcessConfirm")
  return <Dialog open role="alertdialog" testID="port-confirm" accessibilityLabel={tr("delAlertTitle")}
    accessibilityDescription={message()} closeOnBackdropPress={false} onOpenChange={({open}) => { if (!open) cancel() }}
    class="m-auto rounded bg-dialog dark:bg-helper-panel p-3 dark:border dark:border-helper-popover-border shadow-lg" backdropClass="bg-black/50" animation={reduceMotion() ? "none" : "fade"}
    style={{ width: Math.min(420, windowSize().width - 32) }}>
    <View class="h-9">
      <Text class="text-lg font-normal text-helper-heading" style={{lineHeight:24}}>{tr("delAlertTitle")}</Text>
      <Dismiss id="port-dismiss" press={cancel} />
    </View>
    <View class="flex-row items-center gap-3">
      <Image class="size-6 shrink-0 tint-helper-warning" src={Warning} />
      <Text class="flex-1 text-sm font-normal text-dialog-foreground" style={{lineHeight:24}}>{message()}</Text>
    </View>
    <View class="flex-row gap-3 justify-end pt-3">
      <Action id="port-cancel" press={cancel} />
      <Action id="port-approve" primary press={() => p.decide(true)} />
    </View>
    <MessageLayer modal />
  </Dialog>
}

export function SudoDialog(p: {owner: SudoKill}) {
  const owner = p.owner
  const close = () => { void owner.close() }
  cleanup(close)
  return <Dialog open testID="port-sudo-dialog" accessibilityLabel={tr("toolPortKill")}
    animation={reduceMotion() ? "none" : "fade"} closeOnBackdropPress={false}
    onOpenChange={({open}) => { if (!open) close() }}
    backdropClass="bg-black/50" class="mx-auto mb-auto rounded bg-dialog p-4 shadow-lg"
    style={{ width: Math.max(600, windowSize().width * .75), height: windowSize().height * .75,
      marginTop: windowSize().height * .15 }}>
    <View class="h-[40.5px] shrink-0">
      <Text class="text-lg font-normal text-helper-heading" style={{ lineHeight: 25 }}>{tr("toolPortKill")}</Text>
      <Dismiss terminal id="port-sudo-close" press={close} />
    </View>
    <View class="flex-1 min-h-0">
      <Terminal testID="port-terminal" accessibilityLabel={t("terminal")} class="flex-1 min-h-0 w-full"
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17} cursorClass="bg-foreground/60" scrollback={3000}
        ref={view => owner.attach(view)} onData={({data}) => owner.write(data)}
        onResize={({cols, rows}) => owner.resize(cols, rows)} />
    </View>
    <View class="flex-row justify-end pt-4 shrink-0">
      <Action id={owner.finished() ? "port-sudo-confirm" : "port-sudo-cancel"}
        primary={owner.finished()} disabled={owner.closing()} press={close} />
    </View>
    <MessageLayer modal />
  </Dialog>
}
