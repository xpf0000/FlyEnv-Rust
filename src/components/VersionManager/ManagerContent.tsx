import { cleanup, Scroll, Text, View } from "nsh"
import { Button, Terminal, type TerminalRef } from "nsh/base"
import { t } from "../../lang"
import { terminalFamily } from "../../store/Editor"
import { button } from "../UI"
import { ManagerTable } from "./ManagerTable"
import { UpgradeDialog } from "./brew/UpgradeDialog"
import type { BrewUpdates } from "./brew/Updates"

export function ManagerContent(p: Parameters<typeof ManagerTable>[0]) {
  const task = () => p.manager === "brew" && !p.operations?.updates?.relatedBin() ? p.operations?.updates : undefined
  return <View class="flex-1 min-h-0">
    <If when={!!task()?.preview()}>
      <UpgradeDialog preview={task()!.preview()!} warnSeries={task()!.warnSeries()}
        confirm={keep => task()!.confirm(keep)} cancel={() => task()!.decline()} />
    </If>
    <If when={!!task()?.visible()}>
      <PackageTerminal task={task()!} />
    </If>
    <If when={!task()?.visible()}>
      <ManagerTable spacious={p.spacious} manager={p.manager} catalog={p.catalog} operations={p.operations} />
    </If>
  </View>
}

export function PackageTerminal(p: { task: BrewUpdates }) {
  const task = p.task
  let view: TerminalRef | undefined
  let detach: (() => void) | undefined
  cleanup(() => detach?.())
  return <View class="flex-1 min-h-0 overflow-hidden">
    <If when={(!task.port() && !task.installingBrew()) || !!task.diagnostic()}>
      <TaskHeader task={task} />
    </If>
    <View class={task.port() ? "flex-1 min-h-0 px-5 pt-5 pb-[22px]" : "flex-1 min-h-0 p-5"}>
      <Terminal testID="brew-task-terminal" accessibilityLabel={t("brewTask.logs")}
        class="flex-1 min-h-0 bg-card" cursorClass="bg-foreground/60"
        fontFamily={terminalFamily()} fontSize={14} lineHeight={17} scrollback={3000}
        ref={r => {
          if (view === r) return
          detach?.()
          view = r
          detach = task.bind(r)
        }}
        onData={({data}) => task.write(data)}
        onResize={({cols, rows}) => task.resize(cols, rows)} />
    </View>
    <View class="h-[69px] border-t border-border flex-row items-center px-5">
      <Button testID="brew-task-end" accessibilityLabel={t(task.finished() ? "brewTask.ok" : "cancel")}
        disabled={task.waitingForPackage() || task.phase() === "refreshing" || (!task.finished() && task.cancelRequested())}
        onPress={() => task.finished() ? task.dismiss() : task.cancel()}
        class={button + " h-8 px-[15px] border rounded " +
          (task.finished() ? "border-primary bg-primary hover:bg-primary-hover" : "border-border")}>
        <Text class={task.finished() ? "text-sm text-primary-foreground" : "text-sm text-foreground"}>
          {t(task.finished() ? "brewTask.ok" : "cancel")}
        </Text>
      </Button>
    </View>
  </View>
}

function TaskHeader(p: { task: BrewUpdates }) {
  const task = p.task
  return <View class="px-5 pt-4">
      <Text testID="brew-task-status" class="text-sm text-foreground" style={{lineHeight: 24.5}}>
        {t(task.status())}
      </Text>
      <If when={!!task.diagnostic()}>
        <Scroll class="mt-2 max-h-24">
          <Text class="select-text text-xs text-foreground">{task.diagnostic()}</Text>
        </Scroll>
      </If>
  </View>
}
