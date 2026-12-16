import { Image, signal, Text, View } from "nsh"
import { Button, Select } from "nsh/base"
import { MemoryT as T } from "../lang"
import { MemoryManager as memory } from "../manager"
import { MemoryConnectManager as connect } from "./connect-manager"
import { body, client, pathStyle } from "./clients"
import ArrowDown from "../maintenance/icons/ArrowDown.svg"
import Shield from "./Shield.svg"

export function Advanced(p: { stacked: boolean }) {
  const open = signal(false)
  const path = signal("")
  const current = () => connect.projectOperations[client.value + ":" + path()]
  const generic = () => client.value === "generic"
  const items = () => {
    const projects = (memory.projectsResult?.data ?? []).map(item => ({title:item.name, value:item.project_path}))
    if (path() && !projects.some(item => item.value === path())) projects.push({title:path(), value:path()})
    return [{title:T("connectChooseProject"), value:""}, ...projects]
  }
  async function choose() {
    const value = await memory.chooseProject()
    if (value) path.set(value)
  }
  function install() {
    if (client.value === "generic") void connect.copyRules()
    else if (path()) void connect.installProjectRules(client.value, path())
  }
  return <View class={"mt-[18px] " + (p.stacked ? "gap-4" : "flex-row gap-5")}>
    <View class={"flex-row items-center gap-2 " + (p.stacked ? "" : "flex-1 self-start")}>
      <Image src={Shield} class="size-4 tint-memory-subtle" />
      <Text class="text-xs leading-[20.4px] text-memory-faint flex-1">{T("connectStorage")}</Text>
    </View>
    <View class={p.stacked ? "w-full" : "w-[390px] max-w-full"}>
      <Button testID="memory-connect-advanced" accessibilityState={{expanded:open()}} onPress={() => open.set(!open())}
        class={"flex-row items-center gap-2 focus-visible:outline " + (p.stacked ? "self-start" : "self-end")}>
        <Text class="text-[13px] leading-[20.8px] text-memory-hint">{T("connectAdvanced")}</Text>
        <Image src={ArrowDown} class={"size-3 tint-memory-hint " + (open() ? "rotate-180" : "")} />
      </Button>
      <If when={open()}>
        <View class="mt-3 rounded-lg border border-memory-subtle/15 bg-memory-panel p-4">
          <View class="flex-row gap-2 items-center">
            <Text class="text-[15px] font-medium text-memory-text">{T("connectProjectRules")}</Text>
            <Text class="text-xs text-memory-faint">{T("connectOptional")}</Text>
          </View>
          <Text class="my-2 text-[13px] leading-[23.4px] text-memory-muted">{T("connectProjectHelp")}</Text>
          <Text class={body + "font-medium text-memory-text"}>{T("connectChooseProject")}</Text>
          <Select testID="memory-connect-project" accessibilityLabel={T("connectChooseProject")} value={path()}
            items={items()} cover={false} offset={4} onChange={e => path.set(e.value ?? "")}
            popupClass="rounded border border-memory-stroke/20 bg-memory-panel py-1.5 shadow-md"
            itemClass="h-[34px] justify-center px-3 text-sm text-memory-text focus:bg-memory-soft/5 selected:text-memory-gold"
            trigger={<View class="mt-2.5 h-10 flex-row items-center rounded-md border border-memory-subtle/20 bg-memory-bg px-2.5">
              <Text class="flex-1 text-sm truncate text-memory-text">{items().find(item => item.value === path())?.title}</Text>
              <Image src={ArrowDown} class="size-3 tint-memory-hint" />
            </View>} />
          <Button testID="memory-connect-choose" class="self-start mt-2.5 p-0.5 focus-visible:outline" onPress={() => void choose()}>
            <Text class={body + "text-memory-gold"}>{T("chooseDirectory")}</Text>
          </Button>
          <If when={path()}><Text class={pathStyle}>{path()}</Text></If>
          <Button testID="memory-connect-install" disabled={!path() || connect.busy || current()?.status === "running"} onPress={install}
            class="mt-3.5 self-start border rounded-md border-memory-stroke/35 py-2 px-3 focus-visible:outline disabled:opacity-50">
            <Text class={body + "text-memory-gold"}>{T(generic() ? "copyRules" :
              current()?.status === "running" ? "connectRunning" : "connectInstallProject")}</Text>
          </Button>
          <If when={current()}>
            <Text class="text-[13px] mt-2 text-memory-healthy">{T(current()?.status === "complete" ? "connectProjectDone" :
              current()?.status === "failed" ? current()?.errorCode ?? "rules_unavailable" : "connectRunning")}</Text>
          </If>
          <If when={current()?.path}><Text class={pathStyle}>{current()?.path}</Text></If>
          <If when={generic() && connect.feedback.rules}><Text class="text-[13px] mt-2 text-memory-healthy">{T(connect.feedback.rules)}</Text></If>
        </View>
      </If>
    </View>
  </View>
}
