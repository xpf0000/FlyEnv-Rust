import { effect, Scroll, signal, Text, untracked, View } from "nsh"
import { Tab, Tabs } from "nsh/base"
import { header } from "../../components/AiGateway/Controls"
import { panel, Segments, Toggle } from "../../components/UI"
import { locale } from "../../lang"
import { label } from "./lang"
import type { State } from "./State"
import { groupMcpTools, resolveMcpToolGroup } from "./toolGroups"
import type { Tool } from "./Wire"

const heading = "mb-4 text-sm font-medium leading-[24.5px] text-foreground"
const warning = "text-xs text-orange-500 leading-4 mb-4"
function description(tool: Tool) {
  if (!tool.pluginId) return label("toolDescriptions." + tool.name)
  return locale() === "zh-CN" && tool.descriptionZh ? tool.descriptionZh : tool.description
}

function ToolRow(p: { state: State; tool: Tool; approval?: boolean }) {
  const s = p.state
  const name = p.tool.name
  const enabled = () => !!s.config()?.enabledTools.includes(name)
  const policy = () => s.config()?.approval.find(entry => entry.name === name)?.policy || (p.tool.pluginId ? "confirm" : "auto")
  const disabled = () => !s.config() || !!s.saving()
  return <View class="flex-row items-start justify-between border-b border-gray-100 dark:border-gray-700 pb-2 gap-4">
    <View class="gap-1 flex-1 min-w-0">
      <View class="flex-row items-center gap-2 flex-wrap">
        <Text class="font-mono text-sm text-foreground leading-5">{name}</Text>
        <If when={!p.approval && p.tool.risky}>
          <View class="rounded h-5 justify-center px-1.5 border border-warning/50">
            <Text class="text-xs text-warning">{label("risky")}</Text>
          </View>
        </If>
      </View>
      <Text class="text-xs text-gray-500 leading-[19.5px]">{description(p.tool)}</Text>
    </View>
    <If when={p.approval} else={
      <View class="shrink-0 mt-0.5 h-8 justify-center">
        <Toggle preference id={"mcp-toggle-" + name} checked={enabled()} label={name} disabled={disabled()}
          onChange={() => void s.enabled([name], !enabled())} />
      </View>
    }>
      <View class="shrink-0">
        <Segments joined="small" onCard id={"mcp-policy-" + name} value={policy()}
          items={[{ title: label("approvalAuto"), value: "auto", disabled: disabled() },
            { title: label("approvalConfirm"), value: "confirm", disabled: disabled() }]}
          onChange={value => { if (value !== policy()) void s.save({ approval: { name, policy: value } }) }} />
      </View>
    </If>
  </View>
}

export function Tools(p: { state: State }) {
  const s = p.state
  const active = signal("builtin")
  const groups = () => groupMcpTools(s.catalog())
  effect(() => { untracked(() => { void s.tools() }) })
  effect(() => {
    const resolved = resolveMcpToolGroup(groups(), active())
    if (resolved !== active()) active.set(resolved)
  })
  return <View class={panel + " shadow-md"}>
    <View class={header}>
      <Tabs testID="mcp-groups" accessibilityLabel={label("tools")} class="flex-row flex-wrap shrink gap-y-2">
        <Each of={groups()} key={group => group.id}>{group => {
          const selected = () => active() === group().id
          const title = () => group().id === "builtin" ? label("builtinTools") : group().label
          return <Tab selected={selected()} testID={"mcp-group-" + group().id} accessibilityLabel={title()}
            onPress={() => active.set(group().id)}
            class={"h-[22px] px-[11px] flex-row items-center gap-[7px] border rounded focus-visible:ring-2 focus-visible:ring-ring " +
              (selected() ? "bg-primary border-primary" : "border-form-border hover:bg-accent")}>
            <Text class={"text-xs font-medium " + (selected() ? "text-primary-foreground" : "text-foreground")}>{title()}</Text>
            <View class={"min-w-4 h-[13px] px-[5px] rounded-full justify-center items-center " +
              (selected() ? "bg-primary-foreground/20" : "bg-muted")}>
              <Text class={"text-[11px] leading-[13px] " + (selected() ? "text-primary-foreground" : "text-disabled")}>
                {group().tools.length}
              </Text>
            </View>
          </Tab>
        }}</Each>
      </Tabs>
    </View>
    <Each of={groups().filter(g => g.id === active())} key={group => group.id}>{group =>
      <Scroll testID="mcp-tools-scroll" class="min-h-0 flex-1">
        <View class="p-5">
          <Text class={heading}>{label("enabledTools")}</Text>
          <Text class={warning}>{label("riskyTip")}</Text>
          <Text class="text-xs text-gray-500 leading-4 mb-4">{label("pluginToolsRefresh")}</Text>
          <View class="gap-3">
            <Each of={group().tools} key={tool => tool.name}>{tool => <ToolRow state={s} tool={tool()} />}</Each>
          </View>
          <View class="mt-6 pt-5">
            <Text class={heading}>{label("approval")}</Text>
            <Text class={warning}>{label("approvalTip")}</Text>
            <View class="gap-3">
              <Each of={group().tools.filter(tool => tool.risky || !tool.readOnly)} key={tool => tool.name}>
                {tool => <ToolRow state={s} tool={tool()} approval />}
              </Each>
            </View>
          </View>
        </View>
      </Scroll>
    }</Each>
  </View>
}
