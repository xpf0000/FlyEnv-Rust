import { cleanup, platform, Clipboard, Image, Overlay, signal, Text, View, type Bounds, type Signal, type ViewRef } from "nsh"
import { Button, Popover, Slider } from "nsh/base"
import { fail, notify } from "../../core/Notification"
import { locale, t } from "../../lang"
import { icon } from "../UI/icons"
import type { LanguageProject, ProjectOpenTarget } from "./Wire"

const label = (key: string) => t("languageProjects." + key)
const shells: ProjectOpenTarget[] = platform.os === "windows" ? ["PowerShell","PowerShell7"] : ["Terminal"]
const targets: ProjectOpenTarget[] = [...shells, "VSCode", "PhpStorm", "WebStorm", "Sublime"]
const commonEditors = targets.map(target => ({ target, key: "open-" + target }))
const names: Partial<Record<ProjectOpenTarget, string>> = {
  IntelliJ: "IntelliJ IDEA",
  PowerShell7: "PowerShell7+",
  Sublime: "Sublime Text",
}

async function copy(path: string) {
  try {
    const result = await Clipboard.writeText(path)
    if (result === "failed") notify("clipboardError", undefined, true)
    else notify("copied")
  } catch (error) {
    fail(error)
  }
}

export function ProjectMenu(p: {
  project: LanguageProject
  activeMenu: Signal<string>
  disabled: boolean
  editing: boolean
  editor?: ProjectOpenTarget
  action?: { id: string; title: string; icon: string; replaceEdit?: boolean }
  extra: () => void
  open: (target: ProjectOpenTarget) => void
  edit: () => void
  terminal: () => void
  terminalDisabled: boolean
  environment: () => void
  logs: () => void
  configs: () => void
  remove: () => void
  count: number
  index: number
  preview: (index: number) => void
  finish: () => void
}) {
  const id = p.project.id
  const editors = () => p.editor ? [...commonEditors, {
    target: p.editor,
    key: (targets.includes(p.editor) ? "open-extra-" : "open-") + p.editor,
  }] : commonEditors
  const visible = () => p.activeMenu() === id,
    sorting = signal<Bounds | undefined>(undefined)
  let sortRow!: ViewRef
  let leave: ReturnType<typeof setTimeout> | undefined
  let enter: ReturnType<typeof setTimeout> | undefined
  const clear = () => {
    clearTimeout(leave)
    clearTimeout(enter)
  }
  cleanup(() => {
    clear()
    if (visible()) p.activeMenu.set("")
  })
  const sort = async () => {
    const row = await sortRow?.measure()
    if (row && visible()) sorting.set({ origin: row.pagePosition, size: row.bounds.size })
  }
  const finish = () => {
    if (!sorting()) return
    sorting.set(undefined)
    p.finish()
    show(false)
  }
  const show = (next: boolean) => {
    clear()
    if (next && !p.editing) p.activeMenu.set(id)
    else if (visible()) p.activeMenu.set("")
  }
  const hideLater = () => {
    clear()
    leave = setTimeout(() => show(false), 220)
  }
  const item = (key: string, title: string, glyph: string, run: () => void, disabled = false) => (
    <Button
      testID={"project-" + key + "-" + p.project.id}
      accessibilityLabel={title}
      class="h-[35.6px] flex-row items-center gap-3 px-[15px] hover:bg-[#466c99]/50 dark:hover:bg-[#4f5269] focus-visible:bg-[#466c99]/50 disabled:opacity-60"
      disabled={disabled}
      onPress={() => {
        if (key !== "sort") show(false)
        run()
      }}
    >
      <Image src={icon(glyph)} class="size-[13px] tint-white" />
      <Text class="text-sm text-white">{title}</Text>
    </Button>
  )
  return (
    <>
      <Popover
        open={visible()}
        onOpenChange={({ open }) => show(open)}
        placement="left"
        align="start"
        offset={12}
        margin={10}
        popupClass="rounded shadow-md bg-[#91a8c4] dark:bg-[#3f4358]"
        trigger={
          <Button
            disabled={p.editing}
            testID={"project-more-" + p.project.id}
            accessibilityLabel={label("operation")}
            onMouseEnter={() => {
              clear()
              // A delayed hover must not replace a menu opened by a later click.
              const previous = p.activeMenu()
              enter = setTimeout(() => {
                if (p.activeMenu() === previous || !p.activeMenu()) show(true)
              }, 180)
            }}
            onMouseLeave={hideLater}
            class="size-7 items-center justify-center rounded focus-visible:outline"
          >
            <Image
              src={icon("more1")}
              class={visible() ? "size-[22px] tint-warning" : "size-[22px] tint-foreground"}
            />
          </Button>
        }
      >
        <View style={{ width: locale() === "zh-CN" ? 256 : 232 }} onMouseEnter={clear} onMouseLeave={hideLater}>
          {item("open", label("open"), "folder", () => p.open("Finder"))}
          <If when={!p.action?.replaceEdit}>{item("edit", label("editAction"), "edit", p.edit, p.disabled)}</If>
          <If when={!!p.action}>{item(p.action!.id, p.action!.title, p.action!.icon, p.extra, p.action!.replaceEdit && p.disabled)}</If>
          <If when={p.project.isService}>
            {item("terminal", label("terminal"), "play", p.terminal, p.disabled || p.terminalDisabled)}
          </If>
          {item("environment", label("projectEnvironment"), "config", p.environment)}
          {item("copy", label("copyPath"), "dirpath", () => void copy(p.project.path))}
          {item("logs", label("logTitle"), "log", p.logs)}
          <If when={p.project.configPath.length > 0}>
            {item("configs", t("config"), "config", p.configs)}
          </If>
          <Each of={editors()} key={(entry) => entry.key}>
            {(entry) => {
              const target = entry().target
              return item(
                entry().key,
                target === "Terminal" ? label("openTerminal") : target === "VSCode" ? label("openCode") :
                  t("languageProjects.openWith", { app: names[target] ?? target }),
                target === "IntelliJ" ? "idea" : shells.includes(target) ? "terminal" : target.toLowerCase(),
                () => p.open(target),
              )
            }}
          </Each>
          <View ref={sortRow}>{item("sort", label("sort"), "sort", () => void sort(), p.disabled)}</View>
          {item("remove", label("deleteTitle"), "trash", p.remove, p.disabled)}
        </View>
      </Popover>
      <If when={!!sorting()}>
        <Overlay
          anchor={sorting()}
          placement="left"
          offset={12}
          margin={10}
          onPressOutside={finish}
          onCancel={finish}
          class="rounded shadow-md bg-[#91a8c4] dark:bg-[#3f4358]"
        >
          <View class="h-[265px] w-[98px] items-center pt-[35px]">
            <Slider
              testID={"project-position-" + p.project.id}
              accessibilityLabel={label("sort")}
              axis="vertical"
              min={0}
              max={Math.max(1, p.count - 1)}
              step={1}
              value={p.count - 1 - p.index}
              disabled={p.count < 2 || p.disabled}
              class="h-[200px] w-6"
              trackClass="h-[200px] w-6 items-center"
              indicatorClass="h-[200px] w-1.5 rounded-full bg-[#e4e7ed]"
              rangeClass="rounded-full bg-primary"
              thumbClass="size-5 rounded-full border-2 border-primary bg-white hover:size-6"
              onChange={({ value }) => {
                if (typeof value === "number") {
                  show(false)
                  p.preview(p.count - 1 - value)
                }
              }}
            />
          </View>
        </Overlay>
      </If>
    </>
  )
}
