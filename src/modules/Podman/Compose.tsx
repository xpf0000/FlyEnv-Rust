import { cleanup, effect, Image, reduceMotion, Scroll, signal, Text, untracked, View, windowSize, type JSX } from "nsh"
import { Button, Dialog, Input, Menu, MenuItem } from "nsh/base"
import handle from "../../../assets/icons/handle.svg"
import Warning from "../../../assets/icons/element-plus/Warning.svg"
import { link, primary, secondary } from "../../components/AiGateway/Controls"
import { button, confirm, font, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { fail, notify } from "../../core/Notification"
import { label } from "./lang"

export type ProjectRow = { id: string; name: string; flag: string; comment: string; paths: string[] }
export interface ComposeModel {
  installed(): boolean
  projects(): ProjectRow[]
  running(id: string): boolean
  busy(id: string): boolean
  error(id: string): string
  refresh(): void
  save(project: ProjectRow): Promise<boolean>
  remove(project: ProjectRow): Promise<void>
  choose(): Promise<string | null>
  edit(project: ProjectRow, index: number): void
  build(): void
  action(id: string, action: string): Promise<void>
}

const prefix = "podman-compose-"
const small = button + " h-6 px-[11px] border border-form-border rounded bg-card"
const input = "text-sm text-dialog-foreground placeholder:text-disabled px-[10px]"
const outline = "bg-dialog rounded border border-form-border hover:border-disabled focus-within:border-primary"
const menuItem = "h-8 justify-center px-[15px] hover:bg-dropdown-focus focus:bg-dropdown-focus disabled:opacity-50"

function Field(p: { title: string; error?: string; required?: boolean; add?(): void; children: JSX.Element }) {
  return <View class="mb-[18px] relative">
    <View class="h-[22px] mb-2 flex-row items-center">
      <If when={p.required}><Text class="text-sm text-red-500 mr-1">*</Text></If>
      <Text class="text-sm text-dialog-foreground">{label(p.title)}</Text>
      <If when={!!p.add}>
        <Button testID={prefix + "add-path"} class={link + " size-5 ml-3"} onPress={() => p.add?.()}
          accessibilityLabel={label("common.action.add") + " " + label("podman.ComposeFile")}>
          <Image src={icon("Plus")} class="size-3.5 tint-primary" />
        </Button>
      </If>
    </View>
    {p.children}
    <If when={!!p.error}>
      <Text class="text-xs text-error-label mt-0.5">{p.error}</Text>
    </If>
  </View>
}

type FileRow = { key: number; path: string }
function reorder(files: FileRow[], key: number, offset: number) {
  const from = files.findIndex(file => file.key === key)
  const to = Math.max(0, Math.min(files.length - 1, from + offset))
  if (from < 0 || from === to) return files
  const next = [...files]
  next.splice(to, 0, next.splice(from, 1)[0])
  return next
}

function ComposeDialog(p: { model: ComposeModel; project: ProjectRow; close(): void }) {
  const project = p.project
  const model = p.model
  const name = signal(project.name)
  const flag = signal(project.flag)
  const comment = signal(project.comment)
  let sequence = 0
  const files = signal((project.paths.length ? project.paths : [""]).map(path => ({ key: ++sequence, path })))
  const saving = signal(false)
  const choosing = signal(false)
  const locked = () => saving() || choosing()
  const checked = signal<string[]>([])
  const check = (key: string) => checked.update(list => list.includes(key) ? list : [...list, key])
  const paths = () => files().map(file => file.path).filter(path => !!path.trim())
  const nameError = () => name() ? "" : label("common.label.name") + label("podman.require")
  const flagError = () => /^[a-z0-9][a-z0-9_-]*$/.test(flag()) ? "" : label("podman.ComposeNameErrorTips")
  const filesError = () => paths().length ? "" : label("podman.ComposeFileRequire")
  const title = () => label("common.action.add") + " Compose"
  let live = true
  cleanup(() => { live = false })

  function change(key: number, path: string) {
    files.update(rows => rows.map(row => row.key === key ? { ...row, path } : row))
  }
  async function choose(key: number) {
    if (locked()) return
    choosing.set(true)
    try {
      const selected = await model.choose()
      if (live && selected) change(key, selected)
    } catch (error) { if (live) fail(error) }
    finally { choosing.set(false) }
  }
  async function save() {
    if (locked()) return
    if (nameError()) {
      check("name")
      notify(undefined, nameError(), true)
      return
    }
    checked.set(["name", "paths", "flag"])
    if (filesError() || flagError()) return
    saving.set(true)
    try {
      const ok = await model.save({ id: project.id, name: name(), flag: flag(), comment: comment(), paths: paths() })
      if (live && ok) {
        notify("podman.base.success")
        p.close()
      }
    } catch (error) { if (live) fail(error) }
    finally { saving.set(false) }
  }

  return <Dialog testID={prefix + "dialog"} accessibilityLabel={title()} role="dialog"
    animation={reduceMotion() ? "none" : "fade"} closeOnEscape={!locked()} closeOnBackdropPress={!locked()}
    onOpenChange={e => { if (!e.open && !locked()) p.close() }} backdropClass="bg-black/50"
    class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg"
    style={{ width: 600, maxHeight: windowSize().height * 0.82, marginTop: windowSize().height * 0.15 }}>
    <View class="h-[41.5px] shrink-0 flex-row justify-between">
      <Text class="flex-1 text-lg text-foreground">{title()}</Text>
      <Button testID={prefix + "close"} accessibilityLabel={label("common.action.close")} class={button + " -mr-1 -mt-2 size-7"}
        disabled={locked()} onPress={p.close}><Image src={icon("close")} class="size-3 tint-disabled" /></Button>
    </View>
    <Scroll testID={prefix + "fields"} class="shrink min-h-0">
      <View class="pt-2">
        <Field title="common.label.name" required error={checked().includes("name") ? nameError() : ""}>
          <Input testID={prefix + "name"} accessibilityLabel={label("common.label.name")} readonly={locked()}
            value={name()} onChange={e => name.set(e.value)} onBlur={() => check("name")}
            class={input + " h-8 " + outline} autoCorrect={false} autoCapitalize="none" />
        </Field>
        <Field title="podman.ComposeFile" required error={checked().includes("paths") ? filesError() : ""}
          add={() => { if (!locked()) files.update(rows => [...rows, { key: ++sequence, path: "" }]) }}>
          <View class="gap-2">
            <Each of={files()} key={file => file.key}>{(row, index) => {
              const key = row().key
              const title = () => label("podman.ComposeFile") + " " + (index() + 1)
              const multiple = () => files().length > 1
              return <View class="flex-row items-center">
                <If when={multiple()}>
                  <View testID={prefix + "move-" + index()} class="size-[18px] shrink-0 mr-2"
                    accessibilityLabel={title()}
                    onPanEnd={e => {
                      if (!e.cancelled && !locked()) files.update(rows => reorder(rows, key, Math.round(e.translation.y / 40)))
                    }}>
                    <Image src={handle} class="size-[18px] tint-foreground" />
                  </View>
                </If>
                <View class={"flex-1 min-w-0 flex-row items-center h-8 overflow-hidden " + outline}>
                  <Input testID={prefix + "path-" + index()} accessibilityLabel={title()} value={row().path}
                    readonly={locked()} class={input + " flex-1 min-w-0 h-[30px]"} autoCapitalize="none" autoCorrect={false}
                    placeholder={label("podman.PleaseSelectYmlFile")} onBlur={() => check("paths")}
                    onChange={e => change(key, e.value)} />
                  <Button testID={prefix + "choose-" + index()} disabled={locked()} onPress={() => void choose(key)}
                    accessibilityLabel={label("podman.PleaseSelectYmlFile")}
                    class={link + " h-[30px] w-[46px] border-l border-form-border rounded-none bg-muted"}>
                    <Image src={icon("FolderOpened")} class="size-3.5 tint-muted-foreground" />
                  </Button>
                </View>
                <If when={multiple()}>
                  <Button testID={prefix + "remove-path-" + index()} disabled={locked()} class={link + " size-7 ml-2"}
                    accessibilityLabel={label("common.action.delete") + " " + title()}
                    onPress={() => files.update(rows => rows.filter(item => item.key !== key))}>
                    <Image src={icon("Delete")} class="size-3.5 tint-error-label" />
                  </Button>
                </If>
              </View>
            }}</Each>
          </View>
        </Field>
        <Field title="host.projectName" error={checked().includes("flag") ? flagError() : ""}>
          <Input testID={prefix + "flag"} accessibilityLabel={label("host.projectName")} readonly={locked()}
            placeholder="docker-compose -p xxxx" class={input + " h-8 " + outline} autoCorrect={false} autoCapitalize="none"
            value={flag()} onChange={e => flag.set(e.value)} onBlur={() => check("flag")} />
        </Field>
        <Field title="common.label.comment">
          <Input testID={prefix + "comment"} accessibilityLabel={label("common.label.comment")} readonly={locked()}
            multiline class={input + " h-[94px] py-[5px] " + outline} value={comment()} onChange={e => comment.set(e.value)} />
        </Field>
      </View>
    </Scroll>
    <View class="mt-4 flex-row justify-end gap-3 shrink-0">
      <Button testID={prefix + "cancel"} disabled={locked()} class={secondary} onPress={p.close}>
        <Text class="text-sm text-dialog-foreground">{label("base.cancel")}</Text>
      </Button>
      <Button testID={prefix + "confirm"} disabled={locked()} class={primary} onPress={() => void save()}>
        <Text class="text-sm text-primary-foreground">{label("base.confirm")}</Text>
      </Button>
    </View>
  </Dialog>
}

type RowProps = { model: ComposeModel; project: ProjectRow; open(project: ProjectRow): void }
function Commands(p: RowProps) {
  const model = p.model
  const id = p.project.id
  const open = signal(false)
  const running = () => model.running(id)
  const busy = () => model.busy(id)
  let timer: ReturnType<typeof setTimeout> | undefined
  let pressed = false
  const clear = () => clearTimeout(timer)
  cleanup(clear)
  function enter() {
    clear()
    if (!open()) timer = setTimeout(() => open.set(true), 180)
  }
  function leave() {
    clear()
    if (!pressed) timer = setTimeout(() => open.set(false), 220)
  }
  async function remove() {
    const project = p.project
    if (await confirm(label("host.warning"), label("base.delAlertContent"))) await model.remove(project)
  }
  return <Menu open={open()} onOpenChange={event => { clear(); pressed = event.open; open.set(event.open) }}
    placement="bottom" offset={12} align="center"
    popupClass="rounded border border-border bg-popover dark:bg-editor shadow-md"
    trigger={<Button testID={prefix + "menu-" + id} class={link + " size-7"} onMouseEnter={enter} onMouseLeave={leave}
      accessibilityLabel={label("common.label.action") + " " + p.project.name}>
      <Image src={icon("more1")} class={"size-[22px] " + (open() ? "tint-yellow-500" : "tint-foreground group-hover:tint-yellow-500")} />
    </Button>}>
    <View class="py-[5px]" onMouseEnter={clear} onMouseLeave={leave}>
      <MenuItem testID={prefix + "terminal"} class={menuItem}
        onSelect={() => void model.action(id, running() ? "downTerminal" : "upTerminal").catch(fail)}>
        <Text class={font}>{label(running() ? "podman.StopWithTerminal" : "podman.StartWithTerminal")}</Text>
      </MenuItem>
      <MenuItem testID={prefix + "logs"} class={menuItem} onSelect={() => void model.action(id, "composeLogs").catch(fail)}>
        <Text class={font}>{label("base.log")}</Text>
      </MenuItem>
      <MenuItem testID={prefix + "edit"} class={menuItem} disabled={busy()} onSelect={() => p.open(p.project)}>
        <Text class={font}>{label("common.action.edit")}</Text>
      </MenuItem>
      <Each of={p.project.paths} key="index">{(path, index) =>
        <MenuItem testID={prefix + "edit-file-" + index()} class={menuItem} onSelect={() => model.edit(p.project, index())}>
          <Text class={font}>{label("common.action.edit") + " " + path().split("/").pop()}</Text>
        </MenuItem>
      }</Each>
      <MenuItem testID={prefix + "delete"} class={menuItem} disabled={busy()} onSelect={() => void remove().catch(fail)}>
        <Text class={font}>{label("common.action.delete")}</Text>
      </MenuItem>
    </View>
  </Menu>
}

function Spinner(p: { white?: boolean }) {
  return <Image src={icon("Loading")} class={"size-3.5 " + (p.white ? "ml-2 tint-primary-foreground" : "tint-foreground") +
    (reduceMotion() ? "" : " animate-spin")} />
}

function Status(p: { model: ComposeModel; project: ProjectRow }) {
  const model = p.model
  const id = p.project.id
  const running = () => model.running(id)
  return <If when={!!model.error(id)} else={
    <If when={model.busy(id)} else={
      <Button testID={prefix + "toggle-" + id} class={link + " size-[21px]"}
        accessibilityLabel={label(running() ? "common.action.stop" : "common.action.start") + " " + p.project.name}
        onPress={() => void model.action(id, running() ? "down" : "up").catch(fail)}>
        <Image src={icon(running() ? "stop2" : "play")}
          class={"size-[21px] group-hover:tint-primary " + (running() ? "tint-success" : "tint-foreground")} />
      </Button>
    }>
      <Spinner />
    </If>
  }>
    <Button onPress={model.refresh} class={link + " size-[21px]"} testID={prefix + "error-" + id} accessibilityLabel={model.error(id)} tooltip={<Tip text={model.error(id)} />}>
      <Image src={Warning} class="size-[21px] tint-yellow-500" />
    </Button>
  </If>
}

const cell = "justify-center px-3 min-w-0 border-r border-border/60 "
const columns = [
  ["common.label.name", "w-40"], ["host.projectName", "w-40"], ["common.label.path", "flex-1"],
  ["common.label.comment", "flex-1"], ["common.label.status", "w-[110px] items-center"],
  ["common.label.action", "w-[100px] items-center"],
] as const

function Cell(p: { width: string; text: string; path?: boolean }) {
  return <View class={cell + p.width + " group"} tooltip={p.text ? <Tip text={p.text} /> : undefined}>
    <Text class={font + " truncate" + (p.path ? " group-hover:text-yellow-500" : "")}>{p.text}</Text>
  </View>
}

function Projects(p: { model: ComposeModel; open(project: ProjectRow): void }) {
  const width = signal(0)
  return <Scroll horizontal testID={prefix + "table"} bounces={false} class="flex-1 min-h-0 min-w-0 border border-border/60"
    onLayout={e => width.set(e.bounds.size.width)}>
    <View class="h-full" style={{ width: Math.max(690, width() - 2) }}>
      <View class="flex-row shrink-0 border-b border-border/60">
        <Each of={columns} key={col => col[0]}>{col =>
          <View class={cell + col()[1] + " py-2"}>
            <Text class="text-sm font-medium leading-8 text-muted-foreground">{label(col()[0])}</Text>
          </View>
        }</Each>
      </View>
      <Scroll class="flex-1 min-h-0">
        <If when={!p.model.projects().length}>
          <View class="h-[60px] items-center justify-center"><Text class="text-sm text-muted-foreground">{label("empty")}</Text></View>
        </If>
        <Each of={p.model.projects()} key={project => project.id}>{project =>
          <View class="flex-row h-[49px] shrink-0 border-b border-border/60 hover:bg-muted">
            <Cell width="w-40" text={project().name} />
            <Cell width="w-40" text={project().flag} />
            <Cell width="flex-1" path text={project().paths.join(" ")} />
            <Cell width="flex-1" text={project().comment} />
            <View class={cell + "w-[110px] items-center"}><Status model={p.model} project={project()} /></View>
            <View class={cell + "w-[100px] items-center"}><Commands model={p.model} project={project()} open={p.open} /></View>
          </View>
        }</Each>
      </Scroll>
    </View>
  </Scroll>
}

export function ComposePanel(p: { model: ComposeModel }) {
  const model = p.model
  const draft = signal<ProjectRow | undefined>(undefined)
  effect(() => { untracked(() => model.refresh()) })
  async function install() {
    if (model.busy("") || await confirm(label("podman.DockerComposeInstallButton"), "brew install docker-compose")) {
      await model.action("", "installCompose")
    }
  }
  return <View class="w-full flex-1 min-h-0 min-w-0 overflow-hidden gap-2">
    <If when={model.installed()} else={
      <View class="flex-1 p-8 justify-center items-center gap-7">
        <Text class={font}>{label("podman.DockerComposeNoExistsTips")}</Text>
        <Button testID={prefix + "install"} class={primary + " flex-row"} onPress={() => void install().catch(fail)}>
          <Text class="text-sm text-primary-foreground">{label("podman.DockerComposeInstallButton")}</Text>
          <If when={model.busy("")}><Spinner white /></If>
        </Button>
      </View>
    }>
      <View class="flex-row items-center gap-3">
        <Button testID={prefix + "add"} class={small}
          onPress={() => draft.set({ id: "", name: "", paths: [""], flag: "", comment: "" })}>
          <Text class="text-xs text-dialog-foreground">{label("common.action.add")}</Text>
        </Button>
        <Button testID={prefix + "build"} class={small} onPress={() => model.build()}>
          <Text class="text-xs text-dialog-foreground">{label("podman.Build")}</Text>
        </Button>
      </View>
      <Projects model={model} open={draft.set} />
    </If>
    <If when={!!draft()}><ComposeDialog model={model} project={draft()!} close={() => draft.set(undefined)} /></If>
  </View>
}
