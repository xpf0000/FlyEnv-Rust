import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { scriptTerminal } from "./ScriptTerminal"
import { cleanup, Clipboard, openUrl, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Sheet } from "nsh/base"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { Action, Empty, font, IconButton, outline } from "../../components/UI/index"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang/index"
import type { Operations, PackageEntry, ProjectPackage, ProjectScriptManager } from "./Wire"

registerMessages("nodePackage", {
  missing: ["No package.json in this project.", "项目中没有 package.json。"],
  script: ["Script Name", "脚本名称"],
  command: ["Command", "命令"],
  name: ["Package Name", "包名"],
  version: ["Current Version", "当前版本"],
})

const node = new ModuleClient<Installation, Operations>("node")
const text = (key: string) => t("nodePackage." + key)

async function copy(value: string) {
  try {
    const result = await Clipboard.writeText(value)
    if (result === "failed") notify("clipboardError", undefined, true)
    else notify("copied")
  } catch (error) { fail(error) }
}

const managers = ["npm", "yarn", "pnpm"] as const
function PackageTable(p: { title: string; rows: PackageEntry[]; scripts?: boolean; run?: (entry: PackageEntry, manager: ProjectScriptManager) => void }) {
  return <View class={outline}>
    <Text class="border-b border-border px-4 py-3 text-base font-semibold text-foreground">{p.title}</Text>
    <View class="flex-row border-b border-border px-4 py-2">
      <Text class={"w-[38%] " + font}>{text(p.scripts ? "script" : "name")}</Text>
      <Text class={"flex-1 " + font}>{text(p.scripts ? "command" : "version")}</Text>
    </View>
    <If when={p.rows.length} else={<Empty label={t("empty")} />}>
      <Each of={p.rows} key={row => row.name}>{row =>
        <View class="flex-row items-center border-b border-border px-4 py-2">
          <If when={p.scripts} else={
            <Button class="w-[38%] items-start" onPress={() =>
              void openUrl("https://www.npmjs.com/package/" + row().name.split("/").map(encodeURIComponent).join("/")).catch(fail)
            }><Text class={font}>{row().name}</Text></Button>
          }><Text class={"w-[38%] " + font}>{row().name}</Text></If>
          <If when={p.scripts} else={<Text class={"select-text flex-1 " + font}>{row().value}</Text>}>
            <Button testID={"package-copy-" + row().name} accessibilityLabel={t("copy") + " " + row().name}
              class="min-w-0 flex-1 items-start" onPress={() => void copy(row().value)}>
              <Text class={font}>{row().value}</Text>
            </Button>
          </If>
          <If when={!!p.run}><View class="flex-row flex-wrap gap-1">
            <Each of={managers}>{manager =>
              <Action id={"script-" + manager() + "-" + encodeURIComponent(row().name)} label={manager()}
                onPress={() => p.run?.(row(), manager())} />
            }</Each>
          </View></If>
        </View>
      }</Each>
    </If>
  </View>
}

export function PackageButton(p: { id: string; sessions: TerminalSessions }) {
  const open = signal(false)
  const data = signal<ProjectPackage | null>(null)
  const error = signal("")
  let generation = 0
  const load = async () => {
    const turn = ++generation, id = p.id
    data.set(null)
    error.set("")
    open.set(true)
    try {
      const result = await node.specific("package", { id })
      if (turn === generation && p.id === id) data.set(result)
    } catch (cause) {
      if (turn === generation && p.id === id) error.set(cause instanceof Error ? cause.message : String(cause))
    }
  }
  const close = () => { generation++; open.set(false) }
  cleanup(() => { generation++ })
  return <>
    <Action id={"project-package-" + p.id} label="package.json" onPress={() => void load()} />
    <Sheet open={open()} side="right" onOpenChange={event => { if (!event.open) close() }}
      accessibilityLabel="package.json" popupStyle={{ width: Math.round(windowSize().width * .75) }}
      popupClass="bg-card" backdropClass="bg-overlay">
      <View class="flex-1">
        <View class="flex-row items-center gap-3 border-b border-border p-3">
          <IconButton id="package-back" name="close" label={t("close")} onPress={close} />
          <Text class={"select-text min-w-0 flex-1 " + font} style={{numberOfLines: 1}}>{data()?.path || "package.json"}</Text>
          <IconButton id="package-reload" name="icon_refresh" label={t("refresh")} onPress={() => void load()} />
        </View>
        <If when={!!data()?.exists} else={<Empty label={error() || (data() ? text("missing") : t("loading"))} />}>
          <Scroll class="flex-1"><View class="gap-5 p-5">
            <PackageTable title="scripts" rows={data()?.scripts ?? []} scripts run={(entry, manager) => {
              const target = scriptTerminal(p.id, data()!.path, entry, manager)
              close()
              void p.sessions.run(target).catch(fail)
            }} />
            <PackageTable title="dependencies" rows={data()?.dependencies ?? []} />
            <If when={!!data()?.devDependencies.length}>
              <PackageTable title="devDependencies" rows={data()?.devDependencies ?? []} />
            </If>
          </View></Scroll>
        </If>
      </View>
    </Sheet>
  </>
}
