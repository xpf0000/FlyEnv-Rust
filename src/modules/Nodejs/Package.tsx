import { cleanup, Image, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Sheet, Toast } from "nsh/base"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { icon } from "../../components/UI/icons"
import { IconButton, Tip } from "../../components/UI"
import { fail, message } from "../../core/Notification"
import { t } from "../../lang"
import { Dependencies } from "./ProjectPackage/Dependencies"
import { Scripts } from "./ProjectPackage/Scripts"
import { PackageState, text } from "./ProjectPackage/State"
import { scriptTerminal } from "./ScriptTerminal"

// Nodejs/projects/package.vue
export function PackageDrawer(p: { id: string; sessions: TerminalSessions; dismiss: () => void }) {
  const state = new PackageState(p.id)
  const title = () => state.data()?.path || "package.json"
  const open = signal(true), hover = signal(false)
  const close = () => {
    if (!open()) return
    open.set(false)
    state.dispose()
    p.dismiss()
  }
  cleanup(state.dispose)
  void state.load()
  return <Sheet open={open()} side="right" onOpenChange={({open}) => { if (!open) close() }}
    accessibilityLabel="package.json" popupStyle={{width: Math.round(windowSize().width * .75)}}
    popupClass="bg-form-nav" backdropClass="bg-black/50">
    <View class="flex-1 min-h-0">
      <View class="h-[55px] flex-row items-center justify-between pl-3 pr-5"
        onMouseEnter={() => hover.set(true)} onMouseLeave={() => hover.set(false)}>
        <Button testID="package-back" accessibilityLabel={t("close")} onPress={close}
          tooltip={<Tip text={title()} fileTool />} class="min-w-0 shrink flex-row items-center h-8 focus-visible:outline">
          <View class="size-6 items-center justify-center"><Image class="size-[18px] tint-foreground hover:tint-[#fdab1f]" src={icon("delete")} /></View>
          <Text class="ml-3 min-w-0 shrink text-base text-foreground" style={{numberOfLines: 1}}>{title()}</Text>
        </Button>
        <View class={hover() || !state.data()?.exists ? "" : "opacity-0 focus-within:opacity-100"}>
          <IconButton id="package-reload" name="icon_refresh" label={t("refresh")}
            disabled={state.updating()} onPress={() => void state.load()} />
        </View>
      </View>
      <View class="flex-1 overflow-hidden px-5 pb-5 bg-background">
        <Scroll class="flex-1"><View class="flex flex-col gap-5">
          <If when={!state.data()?.exists}>
            <Text class="text-sm text-muted-foreground">{state.error() || (state.loading() ? t("loading") : text("missing"))}</Text>
          </If>
          <Scripts copy={state.copy} scriptsData={state.data()?.scripts ?? []} run={(entry, manager) => {
            const target = scriptTerminal(p.id, state.data()!.path, entry, manager)
            close()
            void p.sessions.run(target).catch(fail)
          }} />
          <Dependencies state={state} />
        </View></Scroll>
      </View>
      <If when={state.message()}>{event =>
        <View class="absolute top-4 left-14 right-14 items-center" style={{pointerEvents: "box-none"}}>
          <Toast testID="package-message" accessibilityLabel={message(event())}
            class={"max-w-full flex-row items-center gap-2 rounded px-4 py-3 " +
              (event().bad ? "bg-error-alert" : "bg-success-alert")}>
            <View class={"size-3.5 rounded-full items-center justify-center " +
              (event().bad ? "bg-error-label" : "bg-success-label")}>
              <Text class="text-xs text-white">{event().bad ? "×" : "✓"}</Text>
            </View>
            <Text class={"min-w-0 shrink select-text text-sm " + (event().bad ? "text-error-label" : "text-success-label")}
              style={{lineHeight: 18}}>{message(event())}</Text>
            <Button testID="package-message-close" accessibilityLabel={t("close")} onPress={state.dismissMessage}
              class="size-3.5 items-center justify-center"><Text class="text-sm text-disabled">×</Text></Button>
          </Toast>
        </View>
      }</If>
    </View>
  </Sheet>
}
