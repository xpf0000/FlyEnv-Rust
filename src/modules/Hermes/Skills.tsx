import { Image, openUrl, Scroll, Text, untracked, View, windowSize } from "nsh"
import { Button, Sheet } from "nsh/base"
import { SkillEditor } from "../../components/Skills/Editor"
import { font, panel, Segments, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import Folder from "../../../assets/icons/element-plus/FolderOpened.svg"
import { header, link, Refresh, Task } from "./Controls"
import { label } from "./lang"
import { InstalledRows, OnlineRows } from "./SkillRows"
import { sources, type SkillState } from "./SkillState"

const titles = ["All", "Official", "Skills.sh", "Well-known", "GitHub", "ClawHub", "LobeHub"]
function Inspect(p: { model: SkillState }) {
  const close = () => p.model.inspected.set(null)
  const width = () => Math.min(windowSize().width * .8, Math.max(220, 86 + Math.ceil((p.model.inspected() ?? "").split("\n")
    .reduce((max, line) => Math.max(max, line.replace(/[^\x00-\x7F]/g, "xx").length), 0) * 8.4)))
  return <Sheet open side="right" accessibilityLabel={label("common.action.preview")} backdropClass="bg-overlay"
    popupClass="bg-card" popupStyle={{ width: width() }} onOpenChange={e => { if (!e.open) close() }}>
    <View class="flex-1 min-h-0">
      <View class="flex-row items-center px-3 pr-5 h-[55px] gap-3">
        <Button testID="hermes-inspect-close" class={link + " size-6"} accessibilityLabel={t("close")} onPress={close}>
          <Image src={icon("delete")} class="size-[18px] tint-foreground group-hover:tint-yellow-500" />
        </Button>
        <Text class="text-sm text-foreground">{label("common.action.preview")}</Text>
      </View>
      <Scroll class="flex-1 min-h-0 py-4 px-5">
        <Text class="font-mono text-sm text-foreground bg-gray-50 dark:bg-gray-900 p-4 select-text">{p.model.inspected() ?? ""}</Text>
      </Scroll>
    </View>
  </Sheet>
}
export function Skills(p: { model: SkillState }) {
  const m = p.model
  const installed = () => m.tab() === "installed"
  const refresh = () => installed() ? void m.refresh() : void m.browse(m.online().page().currentPage, "")
  untracked(() => void m.refresh())
  return <View class={panel + " shadow-md"}>
    <View class={header + " gap-5"}>
      <View class="flex-1 flex-row items-center min-w-0">
        <Text class={font}>{label("common.category.skills")}</Text>
        <Button testID="hermes-skills-dir" class={link + " ml-2 size-5"} tooltip={<Tip text={label("common.skills.openSkillsDir")} />}
          accessibilityLabel={label("common.skills.openSkillsDir")} onPress={() => void m.state.client.specific("openSkillsDir", {}).catch(fail)}>
          <Image src={Folder} class="size-[18px] tint-foreground" />
        </Button>
        <Button testID="hermes-skills-docs" class={link + " ml-3 size-5"} accessibilityLabel={label("common.category.skills")}
          onPress={() => void openUrl("https://hermes-agent.nousresearch.com/docs/skills").catch(fail)}>
          <Image src={icon("http")} class="size-[18px] tint-foreground" />
        </Button>
        <Scroll horizontal bounces={false} class="ml-6 flex-1 min-w-0 h-8">
          <View class="h-8 flex-row items-center">
            <Segments id="hermes-sources" joined="small" onCard value={m.tab()} onChange={m.choose}
              items={[{ value: "installed", title: label("common.state.installed") },
                ...sources.map((value, i) => ({ value, title: titles[i] }))]} />
          </View>
        </Scroll>
      </View>
      <Refresh id="hermes-skills-refresh" busy={installed() ? m.loading() : m.online().loading()} disabled={m.action()} refresh={refresh} />
    </View>
    <If when={installed()} else={<If when={m.state.task.active()} else={<OnlineRows model={m} />}><Task state={m.state} /></If>}>
      <InstalledRows model={m} />
    </If>
    <If when={!!m.item()}><SkillEditor model={m} title={(m.item()?.category ?? "") + "/" + (m.item()?.name ?? "")} /></If>
    <If when={m.inspected() !== null}><Inspect model={m} /></If>
  </View>
}
