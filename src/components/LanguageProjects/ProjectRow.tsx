import { Image, platform, Text, View, type Signal } from "nsh"
import { Button, Tooltip } from "nsh/base"
import { t } from "../../lang"
import { fail, notify } from "../../core/Notification"
import { font, Tip } from "../UI"
import { icon } from "../UI/icons"
import { ProjectLinks } from "./ProjectLinks"
import { ProjectMenu } from "./ProjectMenu"
import { QuickProject } from "./QuickProject"
import type { LanguageProject, ProjectOpenTarget } from "./Wire"
import type { ProjectsProps } from "./Projects"

const label = (key: string) => t("languageProjects." + key)
const clip = { numberOfLines: 1, textOverflow: "ellipsis" } as const
const heading = "text-sm font-semibold text-muted-foreground"
export function ProjectHeader(p: { linksWidth: number; pathWidth: number; runtime?: boolean }) {
  return (
    <View class="h-[53px] flex-row items-center border-b border-border">
      <View class={p.runtime ? "pl-9 pr-6" : "pl-9 pr-3"} style={{ width: p.pathWidth }}>
        <Text class={heading} style={clip}>
          {label("path")}
        </Text>
      </View>
      <View class="px-3" style={{ width: p.linksWidth }}>
        <Text class={heading}>{label("links")}</Text>
      </View>
      <Text class={heading + " w-[100px] px-3"}>{label("columnPort")}</Text>
      <Text class={heading + " w-[160px] px-3"}>{label("version")}</Text>
      <View class="flex-1 px-3">
        <Text class={heading} style={clip}>
          {label("comment")}
        </Text>
      </View>
      <Text class={heading + " w-[110px] px-3"}>{t("service")}</Text>
      <Text class={heading + " w-[110px] text-center"}>{label("operation")}</Text>
    </View>
  )
}

export function ProjectRow(p: {
  page: ProjectsProps
  activeMenu: Signal<string>
  item: LanguageProject
  linksWidth: number
  pathWidth: number
  index: number
  count: number
  disabled: boolean
  editing: boolean
  sorting: boolean
  quick: boolean
  begin: () => void
  change: () => void
  invalid: (escape: () => void) => void
  cancel: () => void
  save: (item: LanguageProject) => void
  open: (target: ProjectOpenTarget) => void
  edit: () => void
  extra: () => void
  remove: () => void
  preview: (index: number) => void
  finish: () => void
}) {
  const runtime = p.page.runtimeProjects && platform.os === "macos"
  const runs = p.page.runs
  const id = p.item.id
  const owned = () => runs.owned(id)
  const pending = () => runs.busy(id)
  const error = () => runs.rowError(id)
  const success = (message: string) => {
    // A row action may finish just before the user opens a log. Let that
    // drawer receive Escape while its module's transient message is visible.
    const files = p.page.files
    const escape = runtime
      ? () => { if (files.active()) void files.close() } : undefined
    notify(message, undefined, false, undefined, escape)
  }
  const terminal = async () => {
    const saved = p.page.store.snapshot()
    if (!saved || !p.item.isService || p.disabled || owned() || pending()) return
    try {
      if (await runs.terminal(id, saved.revision)) success(owned() ? "success" : "languageProjects.dispatched")
    } catch (error) {
      fail(error)
    }
  }
  const run = async (action: "start" | "stop" | "restart") => {
    if (action === "start" && p.item.isSudo && (p.page.presets || p.page.interactiveSudo))
      return terminal()
    if (action === "restart" && p.item.isSudo && p.page.interactiveSudo) {
      if (!await runs.run(id, "stop", p.item.path)) return fail(runs.rowError(id) || p.item.path)
      return terminal()
    }
    return runs.runFromRow(id, action, p.item.path, () => success("success"))
  }
  const role = () => t(owned() ? "stop" : "start")
  const pid = () => runs.state(id)?.pid
  const begin = () => {
    if (!pending() && !p.disabled) p.begin()
  }
  return (
    <View
      testID={"project-row-" + id}
      class={"group/project flex-row items-center " +
        (p.sorting ? "z-10 bg-muted dark:bg-[#32364a] shadow-md" : "border-b border-border hover:bg-muted")}
      style={{ height: p.quick ? 50.3 : 49.2 }}
      focusable
      onPress={({ clickCount }) => {
        if (clickCount === 2 || clickCount === 0) begin()
      }}
      onKeyDown={(e) => {
        if (!p.quick && e.key === "F2") begin()
      }}
    >
      <View class={runtime ? "px-3" : "pl-9 pr-3"} style={{ width: p.pathWidth }}>
        <Button
          class={runtime ?
            "group min-w-0 rounded pl-6 pr-3 py-0.5 focus-visible:outline" : "group min-w-0 rounded focus-visible:outline"}
          testID={"project-path-" + id}
          accessibilityLabel={p.item.path}
          tooltip={<Tip text={p.item.path} />}
          onPress={() => p.open("Finder")}
        >
          <Text class={font + " group-hover:text-[#fdab1f]"} style={clip}>
            {p.item.path}
          </Text>
        </Button>
      </View>
      <If
        when={p.quick}
        else={
          <View class="flex-1 flex-row items-center">
            <View class="px-3" style={{ width: p.linksWidth }}>
              <If when={p.item.isService}>
                <ProjectLinks project={p.item} running={owned()} />
              </If>
            </View>
            <Text class={font + " w-[100px] px-3"} style={clip}>
              {p.item.isService ? (p.page.store.snapshot()?.portInputs.find((raw) => raw.id === p.item.id)?.quickPrimary ?? String(p.item.projectPort)) : ""}
            </Text>
            <Text class={font + " w-[160px] px-3 cursor-pointer hover:text-[#fdab1f]"} style={clip}>
              {p.item.binVersion}
            </Text>
            <View class="min-w-0 flex-1 px-3">
              <Text
                testID={"project-comment-" + id}
                class={
                  p.item.comment
                    ? font
                    : "text-sm text-[#fdab1f] opacity-0 group-hover/project:opacity-100"
                }
                tooltip={p.item.comment ?
                  <Tooltip placement="top" delay={800} class="rounded border border-border bg-popover p-2">
                    <Text class={font}>{p.item.comment || label("quick")}</Text>
                  </Tooltip> : undefined
                }
                style={clip}
              >
                {p.item.comment || (!pending() ? label("quick") : "")}
              </Text>
            </View>
            <View class="w-[110px] flex-row items-center gap-3 px-3">
              <If when={p.item.isService}>
                <If
                  when={pending()}
                  else={
                    <View
                      class={
                        "flex-row items-center gap-3" +
                        (owned() || error()
                          ? ""
                          : " opacity-0 group-hover/project:opacity-100 focus-within:opacity-100")
                      }
                    >
                      <Button
                        testID={"project-run-" + id}
                        accessibilityLabel={role()}
                        tooltip={<Tip text={role() + (pid() ? " · PID " + pid() : "")} />}
                        class="size-7 items-center justify-center rounded focus-visible:outline disabled:opacity-40"
                        disabled={p.disabled || (!runs.ready() && !owned())}
                        onPress={() => void run(owned() ? "stop" : "start")}
                      >
                        <Image
                          src={icon(owned() ? "stop2" : "play")}
                          class={
                            owned()
                              ? "size-[22px] tint-success"
                              : "size-[22px] tint-foreground hover:tint-warning"
                          }
                        />
                      </Button>
                      <If when={owned()}>
                        <Button
                          testID={"project-restart-" + id}
                          accessibilityLabel={t("restart")}
                          tooltip={<Tip text={t("restart")} />}
                          class="size-7 items-center justify-center rounded focus-visible:outline disabled:opacity-40"
                          disabled={p.disabled || !runs.ready()}
                          onPress={() => void run("restart")}
                        >
                          <Image
                            src={icon("icon_refresh")}
                            class="size-[22px] tint-foreground hover:tint-warning"
                          />
                        </Button>
                      </If>
                    </View>
                  }
                >
                  <Image src={icon("icon_refresh")} class="size-[22px] animate-spin tint-primary" />
                </If>
              </If>
            </View>
          </View>
        }
      >
        <QuickProject
          capturePortEscape={p.page.runtimeProjects}
          savedPort={p.page.store.snapshot()?.portInputs.find((raw) => raw.id === p.item.id)?.quickPrimary}
          project={p.item}
          linksWidth={p.linksWidth}
          runtimeLabel={p.page.runtimeLabel}
          installations={p.page.installations}
          disabled={p.page.store.busy()}
          change={p.change}
          invalid={p.invalid}
          save={p.save}
          cancel={p.cancel}
        />
      </If>
      <View class="w-[110px] items-center">
        <ProjectMenu
          project={p.item}
          activeMenu={p.activeMenu}
          disabled={p.disabled || pending()}
          editing={p.editing}
          editor={p.page.editor}
          action={p.page.rowAction}
          extra={p.extra}
          open={p.open}
          edit={p.edit}
          remove={p.remove}
          terminal={() => void terminal()}
          terminalDisabled={owned() || !runs.ready()}
          environment={() => void p.page.files.open(id, "environment")}
          configs={() => void p.page.files.open(id, "configs")}
          logs={() => void p.page.files.open(id, "logs")}
          count={p.count}
          index={p.index}
          preview={p.preview}
          finish={p.finish}
        />
      </View>
    </View>
  )
}
