import { platform, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import icon from "../../../../assets/icons/tools/portkill.svg"
import { nativeTerminalChannel } from "../../../components/Terminal/Provider"
import { messageError, messageSuccess, messageWarning } from "../../../core/Notification"
import type { ToolClient } from "../Client"
import { toolText as tr } from "../lang"
import { createPortController, type PortController } from "./Controller"
import { SudoDialog, WarningDialog } from "./Dialogs"
import { Search } from "./Search"
import { createSudoKill, type SudoKill } from "./Sudo"
import { Table, PortCheck } from "./Table"

export function PortPage(p: {owner: PortController; windows: boolean}) {
  const owner = p.owner
  const sudo = signal(false)
  const question = signal<{all: boolean; submit(): Promise<void>} | null>(null)
  const editing = signal(false)
  const disabled = () => !owner.hasRows() || owner.querying() || owner.killing()
  owner.enter()
  function ask(all: boolean) {
    if (question() || editing() || disabled() || (!all && !owner.selected().length)) return
    question.set({all, submit: owner.selection(all, !p.windows && sudo())})
  }
  function decide(ok: boolean) {
    const action = question()
    question.set(null)
    if (ok) void action?.submit()
  }
  return <View testID="port-kill" class="flex-1 min-h-0 min-w-0">
    <Search owner={owner} editing={value => editing.set(value)} />
    <View class="pt-[30px] flex-1 min-h-0">
      <View class="flex-row items-center gap-3 shrink-0">
        <Button testID="port-kill-selected" accessibilityLabel={tr("cleanSelect")}
          disabled={disabled() || !owner.selected().length} onPress={() => ask(false)}
          class="group h-8 items-center justify-center px-[15px] rounded border border-form-border bg-card hover:bg-helper-button-hover hover:border-helper-button-edge disabled:bg-card disabled:border-form-border focus-visible:outline">
          <Text class={"text-sm font-medium " + (disabled() || !owner.selected().length ? "text-disabled" : "text-dialog-foreground group-hover:text-primary")}>{tr("cleanSelect")}</Text>
        </Button>
        <Button testID="port-kill-all" accessibilityLabel={tr("cleanAll")} disabled={disabled()} onPress={() => ask(true)}
          class="h-8 items-center justify-center px-[15px] rounded border border-error-label bg-error-label hover:opacity-80 disabled:bg-danger-disabled disabled:border-danger-disabled focus-visible:outline">
          <Text class="text-sm font-medium text-primary-foreground">{tr("cleanAll")}</Text>
        </Button>
        <If when={!p.windows}>
          <PortCheck id="port-sudo" label="sudo" sudo checked={sudo()} disabled={owner.killing()} change={checked => sudo.set(checked)} />
        </If>
      </View>
      <Table owner={owner} windows={p.windows} />
    </View>
    <If when={!!question()}><WarningDialog all={!!question()?.all} decide={decide} /></If>
  </View>
}

export function createPortTool(client: ToolClient) {
  const windows = platform.os === "windows"
  const sudo = createSudoKill({
    channel: nativeTerminalChannel,
    open: (stop, options) => client.specific("portSudo", { stop, ...options }),
    warn: detail => messageWarning("", detail),
  })
  const owner = createPortController({
    query: port => client.specific("getPortPids", {port}),
    history: value => client.specific("portHistory", {value}),
    stop: (stop, elevated) => elevated ? sudo.run(stop) : client.specific("stopPortProcesses", stop),
    success: () => messageSuccess("success"),
    empty: () => messageWarning("tools.portNotUse", ""),
    error: reason => messageError(reason, ""),
  })
  return portDefinition(owner, sudo, windows)
}

export function portDefinition(owner: PortController, sudo: SudoKill, windows: boolean) {
  return {
    id: "PortKill", icon, category: "development", label: () => tr("toolPortKill"),
    page: () => <PortPage owner={owner} windows={windows} />,
    dialog: () => <If when={sudo.visible()}><SudoDialog owner={sudo} /></If>,
    running: () => owner.querying() || owner.killing(),
    dispose: () => { void sudo.close() },
  }
}
