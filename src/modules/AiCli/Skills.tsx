import { colorScheme, Image, List, reduceMotion, signal, Text, untracked, View } from "nsh"
import { Button, Popover, Tooltip } from "nsh/base"
import type { Installation } from "../../bridge"
import { ModuleClient } from "../../bridge/ModuleClient"
import { font, panel } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { registerMessages, t } from "../../lang"
import type { Operations as Antigravity } from "./Antigravity/Wire"
import type { Operations as Copilot, Skill } from "./CopilotCli/Wire"
import { createSkillState, type SkillState } from "./SkillState"
import { SkillView } from "./SkillView"
import emptyLight from "../../../assets/icons/mkcert-empty-light.svg"
import emptyDark from "../../../assets/icons/mkcert-empty-dark.svg"
import fileInfo from "../../../assets/icons/fileinfo.svg"
import eye from "../../../assets/icons/eye.svg"

registerMessages("aiSkills", {
  title: ["Skills", "技能"],
  root: ["Open skills directory", "打开技能目录"],
  folder: ["Open skill directory", "打开技能文件夹"],
  reveal: ["Reveal skill file", "定位技能文件"],
  preview: ["Preview", "预览"],
  empty: ["No skills found", "未找到技能"],
  missing: ["Skill file not found", "未找到技能文件"],
  failed: ["Failed to load skill file", "加载技能文件失败"],
  builtin: ["Built-in", "内置"],
  code: ["Code", "源码"],
  both: ["Code and preview", "源码和预览"],
  resize: ["Resize panels", "调整分栏宽度"],
})
const label = (key: string) => t("aiSkills." + key)
const link = "group items-center justify-center rounded active:opacity-70 focus-visible:outline disabled:opacity-40"
const spin = () => reduceMotion() ? "" : " animate-spin"

function Hint(p: { text: string }) {
  return <Tooltip placement="top" delay={300} class="max-w-[480px] rounded-md border border-border bg-popover px-2 py-1">
    <Text class="text-xs text-popover-foreground">{p.text}</Text>
  </Tooltip>
}

function SkillRow(p: { entry: Skill; model: SkillState }) {
  const open = signal(false)
  function choose(action: string) {
    open.set(false)
    if (action === "preview") void p.model.view(p.entry)
    else void p.model.locate(p.entry, action === "reveal")
  }
  return <View class="flex-row items-center justify-between py-3 px-2 gap-4 border-b border-border">
    <View class="flex-1 min-w-0 overflow-hidden">
      <View class="flex-row items-center gap-2">
        <Text class={font + " font-medium shrink truncate leading-[24.5px]"}>{p.entry.name}</Text>
        <If when={p.entry.builtin}>
          <Text class="text-xs text-muted-foreground rounded bg-muted px-1.5 py-0.5">{label("builtin")}</Text>
        </If>
      </View>
      <View class="mt-1" tooltip={p.entry.description ? <Hint text={p.entry.description} /> : undefined}>
        <Text class="text-xs text-muted-foreground truncate leading-[21px]">{p.entry.description}</Text>
      </View>
    </View>
    <Popover open={open()} placement="left" align="start" offset={12}
      onOpenChange={event => open.set(event.open)} popupClass="rounded shadow-md bg-popover py-1"
      trigger={<Button testID={"ai-skills-more-" + p.entry.id} class={link + " size-[22px]"}
        accessibilityLabel={t("action") + " · " + p.entry.name} hasPopup expanded={open()}>
        <Image src={icon("more1")} class="size-[22px] tint-foreground group-hover:tint-primary" />
      </Button>}>
      <Each of={p.entry.located ? ["folder", "reveal", "preview"] : ["preview"]} key={key => key}>
        {action => <Button testID={"ai-skills-" + action()} accessibilityLabel={label(action())}
          class="h-9 flex-row items-center gap-3 px-[15px] hover:bg-muted focus-visible:bg-muted"
          onPress={() => choose(action())}>
          <Image src={action() === "folder" ? icon("folder") : action() === "preview" ? eye : fileInfo}
            class="size-[13px] tint-popover-foreground" />
          <Text class="text-sm text-popover-foreground">{label(action())}</Text>
        </Button>}
      </Each>
    </Popover>
  </View>
}

function Skills(p: { model: SkillState }) {
  const model = p.model
  untracked(() => { void model.refresh() })
  return <View testID="ai-skills" class={panel + " shadow-md"}>
    <View class="shrink-0 flex-row items-center justify-between gap-4 px-3 py-3.5 border-b border-border">
      <View class="flex-row items-center gap-2">
        <Text class={font}>{label("title")}</Text>
        <Button testID="ai-skills-root" class={link + " size-[18px]"} accessibilityLabel={label("root")}
          tooltip={<Hint text={label("root")} />} disabled={!model.ready() || model.locating()} onPress={() => void model.locate()}>
          <Image src={icon("FolderOpened")} class="size-[18px] tint-foreground group-hover:tint-primary" />
        </Button>
      </View>
      <Button testID="ai-skills-refresh" class={link + " size-[30px]"} accessibilityLabel={t("refresh")}
        disabled={model.loading()} onPress={() => void model.refresh()}>
        <Image src={icon("icon_refresh")} class={"size-6 tint-foreground group-hover:tint-primary" + (model.loading() ? spin() : "")} />
      </Button>
    </View>
    <View class="flex-1 min-h-0 min-w-0 overflow-hidden">
      <View class="p-5 flex-1 min-h-0 min-w-0 overflow-hidden">
        <If when={model.rows().length} else={
          <If when={!model.loading()}>
            <View testID="ai-skills-empty" class="py-10 items-center gap-5">
              <Image src={colorScheme() === "dark" ? emptyDark : emptyLight} class="w-40 h-[174px]" />
              <Text class="text-sm text-muted-foreground">{label("empty")}</Text>
            </View>
          </If>
        }>
          <List testID="ai-skills-list" class="flex-1 min-h-0" each={model.rows()} estimatedItemSize={70}
            keyExtractor={row => row.id} accessibilityLabel={label("title")}>
            {row => <SkillRow entry={row()} model={model} />}
          </List>
        </If>
      </View>
      <If when={model.loading()}>
        <View class="absolute inset-0 justify-center items-center bg-card/80" accessibilityState={{ busy: true }}>
          <Image src={icon("Loading")} class={"size-10 tint-primary" + spin()} accessibilityLabel={t("loading")} />
        </View>
      </If>
    </View>
    <If when={!!model.item()}><SkillView model={model} /></If>
  </View>
}

export function createSkills(id: "antigravity" | "copilotCli", current: () => boolean) {
  const client = new ModuleClient<Installation, Copilot>(id)
  const prepare = id === "antigravity" ? new ModuleClient<Installation, Antigravity>(id) : undefined
  const model = createSkillState(client, current, prepare ? () => prepare.specific("prepareSkillsDir", {}) : undefined)
  return { title: () => label("title"), page: () => <Skills model={model} />,
    dirty: model.dirty, inUse: model.inUse, dispose: model.dispose }
}
