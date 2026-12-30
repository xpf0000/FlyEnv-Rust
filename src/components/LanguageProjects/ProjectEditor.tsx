import { hideFloatingActionsWhileEditing } from "../../store/FloatingActions"
import { cleanup, computed, effect, Image, keymap, platform, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Select, Sheet, Tab, Tabs } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { Action, confirm, Glyph } from "../UI"
import { t } from "../../lang"
import { icon } from "../UI/icons"
import type { LanguageProject, ProjectList } from "./Wire"
import { runtimeSelection } from "./RuntimeSelection"
import type { ProjectStore } from "./ProjectStore"
import { splitProjectFile } from "./ProjectPaths"
import { portInputs, prepareProject, startFile } from "./ProjectDraft"
import { Block, Browse, CheckLine, FormInput, label, Mode, outlined } from "./ProjectFields"
import { FileEntries } from "./ProjectFileEntries"

export type LaunchPresets = {
  items: { value: string; title: string }[]
  selectPreset?(row: LanguageProject, preset: string): LanguageProject
  forSave?(row: LanguageProject, fullEdit: boolean): LanguageProject
  secondary?: {
    title(): string
    placeholder(): string
    versions(): Promise<Installation[]>
    show(row: LanguageProject): boolean
  }
  config?: {
    title(): string
    managed(row: LanguageProject): boolean
    create(row: LanguageProject): Promise<LanguageProject>
  }
  scriptTitle: string
  scriptPlaceholder: string
  needsScript(project: LanguageProject): boolean
  editable(project: LanguageProject): boolean
  generate(project: LanguageProject): LanguageProject
  inspect(project: LanguageProject, changedDirectory: boolean, explicitPreset?: boolean): Promise<LanguageProject>
}

export function ProjectEditor(p: {
  presets?: LaunchPresets
  nativePaths?: boolean
  moduleId: string
  runtimeLabel: string
  project: LanguageProject
  revision: string
  store: ProjectStore
  scanError: () => string
  retryScan: () => Promise<boolean>
  installations: () => Installation[]
  close: () => void
  touched: () => void
}) {
  hideFloatingActionsWhileEditing()
  const read = (item: LanguageProject, saved?: ProjectList) =>
    portInputs(item, saved?.portInputs.find((raw) => raw.id === item.id))
  const presets = p.presets
  const generate = (row: LanguageProject) => presets?.generate(row) ?? row
  const draft = signal(generate({ ...p.project }))
  const revision = signal(p.revision)
  const ports = signal(read(p.project, p.store.snapshot()))
  const errors = signal({ path: false, launch: false, primary: false, additional: false })
  const choosing = signal(false)
  const message = signal("")
  let active = true
  cleanup(() => { active = false })
  const busy = () => p.store.busy() || choosing()
  const composing = signal(false)
  const selecting = signal(false)
  const canClose = () => !busy() && !composing() && !selecting()
  effect(() => {
    if (canClose())
      return keymap.bind("escape", p.close, { when: "always" })
  })
  let manualPort = false
  const update = (change: Partial<LanguageProject>) => {
    if (p.store.busy()) return
    p.touched()
    message.set("")
    errors.set({ path: false, launch: false, primary: false, additional: false })
    if (presets && ("launchScript" in change || "launchPreset" in change || "path" in change)) {
      inspection++
      pending = undefined
    }
    if (presets?.config && !("launchPreset" in change) && ("path" in change || "launchScript" in change)) {
      change.launchRevision = undefined
      manualPort = false
      if ("launchScript" in change) change.launchManaged = presets.config.managed(draft())
    }
    draft.update(item => generate({ ...item, ...change }))
  }
  let lastDirectory = p.project.path.trim()
  let inspection = 0
  let pending: Promise<void> | undefined
  const inspect = (directory = false, explicitPreset = false) => {
    const row = draft()
    const path = row.path.trim()
    if (!presets || !path || (directory && path === lastDirectory)) return pending
    if (presets.config && !directory && row.launchRevision !== undefined) return pending
    const primary = ports().primary
    const current = ++inspection
    const changed = directory && path !== lastDirectory
    // A directory scan may finish after the user has continued editing unrelated fields.
    // A later explicit script or preset choice owns the form from that point onward.
    pending = presets.inspect(row, changed, explicitPreset).then(next => {
      if (!active || current !== inspection || draft().path !== row.path) return
      const existing = draft().configPath
      const additions = next.configPath.slice(row.configPath.length)
        .filter(file => !existing.some(item => item.path === file.path))
      lastDirectory = path
      message.set("")
      const readPort = presets.config && !manualPort && primary === ports().primary && next.projectPort !== row.projectPort
      if (readPort) ports.update(value => ({ ...value, primary: String(next.projectPort) }))
      draft.set(generate({
        ...draft(), path: next.path, launchPreset: next.launchPreset,
        ...(presets.config ? { launchRevision: next.launchRevision, launchManaged: next.launchManaged } : {}),
        ...(readPort ? { projectPort: next.projectPort } : {}),
        launchScript: next.launchScript, configPath: [...existing, ...additions],
      }))
    }).catch(error => {
      if (active && current === inspection && draft().path === row.path) message.set(String(error))
    }).finally(() => {
      if (current === inspection) pending = undefined
    })
    return pending
  }
  const setPorts = (patch: Partial<ReturnType<typeof portInputs>>) => {
    if (busy()) return
    p.touched()
    ports.update((value) => ({ ...value, ...patch }))
    if (presets && patch.primary !== undefined) {
      manualPort = true
      update({ projectPort: Number(patch.primary) || 3000 })
    }
    errors.update((value) => ({ ...value, primary: false, additional: false }))
  }
  const choose = async (key: "path" | "launchScript" | "runFile" | "pidPath" | "envFile") => {
    if (busy()) return
    choosing.set(true)
    try {
      if (pending) await pending
      if (!active) return
      const before = draft()
      // The ordinary ProjectEdit calls chooseRoot("envFile") in directory
      // mode. Both specialised editors have their own file chooser.
      const directory = key === "path" ||
        (p.nativePaths && platform.os === "macos" && !presets && key === "envFile")
      const hidden = p.nativePaths && platform.os === "macos"
      const value = await (directory ? FlyEnv.chooseProjectDirectory(hidden) : FlyEnv.chooseProjectLaunchFile(hidden))
      if (active && value && draft().path === before.path && draft()[key] === before[key]) {
        if (key === "launchScript") {
          const inferDirectory = !presets?.config && !before.path
          update({ launchScript: value, ...(inferDirectory ? { path: splitProjectFile(value).directory } : {}) })
        } else update(key === "runFile" ? startFile(draft(), value, true, !!p.nativePaths) : { [key]: value })
        if (key === "path" || key === "launchScript") await inspect(key === "path")
      }
    } catch (error) {
      if (active) message.set(String(error))
    } finally {
      if (active) choosing.set(false)
    }
  }
  const pickEntry = async (kind: "configPath" | "logPath", index: number) => {
    const root = draft().path.trim()
    const row = draft()[kind][index]
    const current = () => active && draft().path.trim() === root && draft()[kind][index] === row
    if (!root || !row || busy()) return
    choosing.set(true)
    try {
      const file = await FlyEnv.chooseProjectFile(p.moduleId, root, kind, p.nativePaths && platform.os === "macos")
      if (file && current()) {
        const name = row.name.trim() || splitProjectFile(file.path, !!p.nativePaths).name
        update({ [kind]: draft()[kind].map((item, i) => i === index ? { ...file, name } : item) })
      }
    } catch (error) {
      if (current()) message.set(String(error))
    } finally {
      if (active) choosing.set(false)
    }
  }
  const secondary = presets?.secondary
  const versions = signal<Installation[]>([])
  const versionError = signal("")
  const loadVersions = async () => {
    if (!secondary) return
    versionError.set("")
    try {
      const rows = await secondary.versions()
      if (active) {
        versions.set(rows)
        if (draft().launchPhpBin) draft.update(row => ({ ...row,
          launchPhpVersion: rows.find(item => item.bin === row.launchPhpBin)?.version ?? "" }))
      }
    } catch (error) {
      if (active) versionError.set(String(error))
    }
  }
  if (secondary) void loadVersions()
  if (presets && draft().path) void inspect()
  const createConfig = async () => {
    if (!presets?.config || busy()) return
    choosing.set(true)
    try {
      if (pending) await pending
      if (!active) return
      if (draft().launchRevision === undefined) await inspect()
      if (!active || message()) return
      const port = Number(ports().primary)
      if (!Number.isInteger(port) || port < 1 || port > 65535) {
        errors.update(value => ({ ...value, primary: true }))
        message.set(label("invalidPorts"))
        return
      }
      const next = await presets.config.create({ ...draft(), projectPort: port })
      if (active) update(next)
    } catch (error) {
      if (active) message.set(String(error))
    } finally {
      if (active) choosing.set(false)
    }
  }
  const choices = computed(() => [
    { value: "default", title: label("system") },
    ...p.installations().filter((row) => row.version && row.bin)
      .map((row) => ({ value: row.bin, title: row.version + "-" + row.bin })),
  ])
  const selected = () => runtimeSelection(draft(), p.installations())
  const title = () => label(draft().id ? "editAction" : "addAction")
  const bind = (path: string) => {
    const item = p.installations().find((row) => row.bin === path)
    if (path === "default" || item)
      update({ binBin: item?.bin ?? "", binVersion: item?.version ?? "", binPath: item?.installDir ?? "" })
  }
  const save = async () => {
    if (busy()) return
    if (presets) {
      choosing.set(true)
      try {
        if (pending) await pending
        if (!active) return
        await inspect(draft().path.trim() !== lastDirectory)
      } finally {
        choosing.set(false)
      }
      if (!active || message()) return
    }
    const result = prepareProject(draft(), ports().primary, ports().additional, !!presets)
    errors.set(result.errors)
    if (result.item && await p.store.save(revision(), result.item, true) && active) p.close()
  }
  const reload = async () => {
    if (!(await confirm(label("reload"), label("replace"))) || !active) return
    if (!(await p.store.load(true)) || !active) return
    const saved = p.store.snapshot()!
    const fresh = saved.items.find((item) => item.id === draft().id)
    if (draft().id && !fresh) return p.close()
    if (presets?.config && (!fresh || saved.revision === revision())) {
      draft.update(row => ({ ...row, launchRevision: undefined }))
      await inspect()
      revision.set(saved.revision)
      return
    }
    if (fresh) {
      manualPort = false
      inspection++
      pending = undefined
      lastDirectory = fresh.path.trim()
      draft.set(generate({ ...fresh }))
      ports.set(read(fresh, saved))
      if (presets && fresh.path) void inspect()
    }
    message.set("")
    errors.set({ path: false, launch: false, primary: false, additional: false })
    revision.set(saved.revision)
  }
  return (
    <Sheet open side="right" accessibilityLabel={title()} closeOnBackdropPress={false}
      onOpenChange={({ open }) => { if (!open && canClose()) p.close() }}
      popupStyle={{ width: Math.min(presets ? 600 : 550, windowSize().width) }} popupClass="bg-form-surface" backdropClass="bg-black/50">
      <View class="flex-1 min-h-0">
        <View class="h-[55px] flex-row items-center justify-between bg-form-nav pl-3 pr-5">
          <Button testID="project-cancel" accessibilityLabel={t("close")} disabled={busy()}
            class="group h-9 flex-row items-center gap-3" onPress={p.close}>
            <View class="size-6 items-center justify-center">
              <Image src={icon("close")} class="size-[18px] tint-foreground group-hover:tint-[#fdab1f]" />
            </View>
            <Text class="text-base text-foreground">{title()}</Text>
          </Button>
          <Button testID="project-save" accessibilityLabel={t("save")} class={outlined}
            onPress={() => void save()} disabled={busy()}>
            <If when={p.store.busy() && !p.store.fetching()}>
              <Image src={icon("icon_refresh")} class="size-3.5 animate-spin tint-foreground" />
            </If>
            <Text class="text-sm font-medium text-foreground">{t("save")}</Text>
          </Button>
        </View>
        <If when={!!message() || !!p.store.error()}>
          <View class="flex-row items-center gap-2 px-3 py-2">
            <Text accessibilityLiveRegion="assertive" class="flex-1 text-sm text-destructive">
              {message() || p.store.error()}
            </Text>
            <If when={!!p.store.error() || (!!presets?.config && !!message())}>
              <Action id="project-reload" label={label("reload")} onPress={() => void reload()} disabled={busy()} />
            </If>
          </View>
        </If>
        <Scroll testID="project-editor-fields" class="flex-1 min-h-0">
          <View class="px-3 pt-3 pb-[52px]">
            <Block first title={label("basic")}>
              <FormInput composition={composing.set} id="project-comment" placeholder={label("comment")} value={draft().comment}
                change={(comment) => update({ comment })} disabled={busy()} />
              <View class="mt-4 mb-4 flex-row items-end">
                <View class="flex-1 min-w-0">
                  <FormInput composition={composing.set} id="project-directory" placeholder={label("directory")} value={draft().path}
                    change={(path) => update({ path })} onBlur={() => void inspect(true)} disabled={busy()} error={errors().path} />
                </View>
                <Browse directory id="project-choose" disabled={busy()} choose={() => void choose("path")} />
              </View>
              <If when={!presets}><CheckLine id="project-service" title={label("service")} value={draft().isService}
                disabled={busy()} change={() => update({ isService: !draft().isService })} /></If>
            </Block>
            <Block title={presets ? p.runtimeLabel : label("version")}>
              <If when={!!p.scanError()}>
                <View class="flex-row items-center gap-2">
                  <Text class="flex-1 text-sm text-destructive">{p.scanError()}</Text>
                  <Action label={t("retry")} onPress={() => void p.retryScan()} disabled={busy()} />
                </View>
              </If>
              <Select testID="project-runtime" accessibilityLabel={p.runtimeLabel}
                onOpenChange={({ open }) => selecting.set(open)} items={choices()} value={selected()} onChange={({ value }) => { if (value) bind(value) }}
                disabled={busy()} cover={false} offset={12} popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
                renderItem={item => <Text testID={"project-choice-" + encodeURIComponent(item.value)}
                  style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{item.title}</Text>}
                itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
                trigger={
                  <View class="h-8 w-full flex-row items-center gap-2 rounded border border-form-border bg-dialog px-3 hover:border-primary">
                    <Text class={"flex-1 text-sm " + (draft().binBin ? "text-foreground" : "text-disabled")}
                      style={{ numberOfLines: 1 }}>
                      {draft().binBin ? choices().find((choice) => choice.value === selected())?.title ?? selected()
                        : label("selectVersion")}
                    </Text>
                    <Text class="text-disabled">⌄</Text>
                  </View>
                } />
              <If when={!!presets}>
                <Tabs class="mt-4 h-6 self-start flex-row rounded overflow-hidden border border-form-border bg-dialog">
                  <Each of={presets?.items ?? []} key={item => item.value}>{item =>
                    <Tab testID={"project-preset-" + item().value} accessibilityLabel={item().title}
                      selected={item().value === draft().launchPreset} disabled={busy()}
                      onPress={() => {
                        update(presets?.selectPreset?.(draft(), item().value) ?? { launchPreset: item().value })
                        void inspect(!!presets?.config && draft().path.trim() !== lastDirectory, true)
                      }}
                      class={"justify-center border-r border-form-border px-[11px] " +
                        (item().value === draft().launchPreset ? "bg-primary" : "hover:bg-accent")}>
                      <Text class={item().value === draft().launchPreset ? "text-xs text-primary-foreground" : "text-xs text-foreground"}>
                        {item().title}
                      </Text>
                    </Tab>
                  }</Each>
                </Tabs>
              </If>
            </Block>
            <If when={!presets?.config && !!presets?.needsScript(draft())}>
              <Block title={presets?.scriptTitle ?? ""}>
                <View class="flex-row items-end">
                  <View class="min-w-0 flex-1">
                    <FormInput composition={composing.set} id="project-script" placeholder={presets?.scriptPlaceholder ?? ""}
                      value={draft().launchScript ?? ""} disabled={busy()}
                      change={launchScript => update({ launchScript })} onBlur={() => void inspect()} />
                  </View>
                  <Browse id="project-script-choose" disabled={busy()} choose={() => void choose("launchScript")} />
                </View>
              </Block>
            </If>
            <If when={!!secondary?.show(draft())}>
              <Block title={secondary?.title() ?? ""}>
                <Select testID="project-secondary-runtime" accessibilityLabel={secondary?.title()}
                  onOpenChange={({ open }) => selecting.set(open)}
                  items={[{ value: "default", title: label("system") }, ...versions().map(row =>
                    ({ value: row.bin, title: row.version + "-" + row.bin }))]}
                  value={draft().launchPhpBin || "default"}
                  onChange={({ value }) => {
                    const row = versions().find(item => item.bin === value)
                    if (value === "default" || row) update({ launchPhpBin: row?.bin ?? "", launchPhpVersion: row?.version ?? "" })
                  }}
                  disabled={busy()} cover={false} offset={12}
                  popupClass="rounded border border-border bg-popover dark:bg-editor py-[6px] shadow-md"
                  itemClass="h-[34px] justify-center px-5 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary selected:font-semibold"
                  trigger={
                    <View class="h-8 w-full flex-row items-center gap-2 rounded border border-form-border bg-dialog px-3 hover:border-primary">
                      <Text class={"flex-1 text-sm " + (draft().launchPhpBin ? "text-foreground" : "text-disabled")}
                        style={{ numberOfLines: 1 }}>
                        {draft().launchPhpBin ? (draft().launchPhpVersion ? draft().launchPhpVersion + "-" : "") + draft().launchPhpBin : secondary?.placeholder()}
                      </Text>
                      <Text class="text-disabled">⌄</Text>
                    </View>
                  } />
                <If when={!!versionError()}>
                  <Text class="text-sm text-destructive">{versionError()}</Text>
                  <Action label={t("retry")} onPress={() => void loadVersions()} disabled={busy()} />
                </If>
              </Block>
            </If>
            <If when={draft().isService}>
              <If when={!presets} else={<>
                <Block title={label("portSetting")}>
                  <View class="flex-row items-center gap-10">
                    <Text class="w-[100px] text-base text-foreground">{label("tcpPort")}</Text>
                    <View class="flex-1">
                      <FormInput composition={composing.set} id="project-port" numeric placeholder={label("tcpPort")} disabled={busy()}
                        value={ports().primary} error={errors().primary} change={primary => setPorts({ primary })} />
                    </View>
                  </View>
                </Block>
                <If when={!!presets?.config && !!presets?.needsScript(draft())}>
                  <Block title={presets?.config?.title() ?? ""} action={
                    <Button testID="project-config-create" accessibilityLabel={label("addAction")} class="size-6 items-center justify-center"
                      onPress={() => void createConfig()} disabled={busy()}><Glyph name="Plus" size={14} /></Button>
                  }>
                    <View class="flex-row items-end">
                      <View class="min-w-0 flex-1">
                        <FormInput composition={composing.set} id="project-script" placeholder={presets?.scriptPlaceholder ?? ""}
                          value={draft().launchScript ?? ""} disabled={busy()}
                          change={launchScript => update({ launchScript })} onBlur={() => void inspect()} />
                      </View>
                      <Browse id="project-script-choose" disabled={busy()} choose={() => void choose("launchScript")} />
                    </View>
                  </Block>
                </If>
                <Block title={label("runSetting")}>
                  <If when={presets?.editable(draft())} else={
                    <Scroll class="h-[120px] rounded-lg border border-form-line overflow-hidden">
                      <View selectable testID="project-command" accessibilityLabel={label("runCommand")} class="p-[10px]">
                        <Text class="text-base text-foreground">{draft().runCommand}</Text>
                      </View>
                    </Scroll>
                  }>
                    <FormInput composition={composing.set} multiline id="project-command" placeholder={label("runCommand")}
                      value={draft().runCommand} change={runCommand => update({ runCommand })}
                      error={errors().launch} disabled={busy()} />
                  </If>
                </Block>
              </>}>
              <Block title={label("runSetting")}>
                <View class="mb-4 h-[22.5px] flex-row items-center justify-between">
                  <Text class="text-[15px] font-semibold text-foreground dark:text-form-line">{label("mode")}</Text>
                  <Mode id="project-mode" compact value={draft().commandType} items={["command", "file"]}
                    disabled={busy()} change={(v) => { if (v === "command" || v === "file") update({ commandType: v }) }} />
                </View>
                <If when={draft().commandType === "command"} else={
                  <View class="flex-row items-end">
                    <View class="flex-1 min-w-0">
                      <FormInput composition={composing.set} id="project-file" placeholder={label("runFile")} value={draft().runFile} error={errors().launch}
                        change={(value) => update(startFile(draft(), value, false, !!p.nativePaths))} disabled={busy()} />
                    </View>
                    <Browse id="project-file-choose" disabled={busy()} choose={() => void choose("runFile")} />
                  </View>
                }>
                  <View class="pb-[6px]"><FormInput composition={composing.set} multiline id="project-command" placeholder={label("runCommand")}
                    value={draft().runCommand} change={(runCommand) => update({ runCommand })}
                    error={errors().launch} disabled={busy()} /></View>
                </If>
                <If when={platform.os !== "windows"}>
                  <CheckLine id="project-sudo" title={label("sudo")} value={draft().isSudo} disabled={busy()}
                    change={() => update({ isSudo: !draft().isSudo })} />
                </If>
              </Block>
              <Block title={label("portSetting")}>
                <View class="mb-4 flex-row items-end gap-10">
                  <Text class="w-[100px] text-base leading-6 text-foreground dark:text-form-line">{label("port")}</Text>
                  <View class="min-w-0 flex-1">
                    <FormInput composition={composing.set} id="project-port" numeric placeholder={label("tcpPort")} disabled={busy()}
                      value={ports().primary} error={errors().primary} change={(primary) => setPorts({ primary })} />
                  </View>
                </View>
                <If when={ports().warning}>
                  <Text class="mb-4 rounded bg-warning/10 p-3 text-sm text-warning">{label("storedPorts")}</Text>
                </If>
                <Text class="mb-2 text-base leading-6 text-foreground dark:text-form-line">{label("morePorts")}</Text>
                <If when={ports().additional === null}>
                  <Button testID="project-ports-reset" disabled={busy()} onPress={() => setPorts({ additional: [] })}
                    class={outlined + " mb-2 self-start"}>
                    <Text class="text-sm text-foreground">{label("removePort")}</Text>
                  </Button>
                </If>
                <Each of={(ports().additional ?? []).map((_, i) => i)} key={(i) => i}>
                  {(index) => (
                    <View class="mb-2 flex-row items-center gap-2">
                      <View class="w-[177px]">
                        <FormInput composition={composing.set} id={"project-port-" + index()} numeric placeholder="" accessibilityLabel={label("morePorts")} disabled={busy()}
                          value={ports().additional?.[index()] ?? ""} error={errors().additional}
                          change={(text) => setPorts({ additional: ports().additional!.map((old, i) => i === index() ? text : old) })} />
                      </View>
                      <Button testID={"project-port-remove-" + index()} accessibilityLabel={label("removePort")}
                        class={outlined} disabled={busy()} onPress={() =>
                          setPorts({ additional: ports().additional!.filter((_, i) => i !== index()) })}>
                        <Glyph name="Delete" size={14} />
                      </Button>
                    </View>
                  )}
                </Each>
                <Button testID="project-port-add" class={outlined} disabled={busy() || ports().additional === null}
                  onPress={() => setPorts({ additional: [...ports().additional!, ""] })}>
                  <Glyph name="Plus" size={14} />
                  <Text class="text-sm font-medium text-foreground">{label("addPort")}</Text>
                </Button>
                <Text class="mt-3 text-xs leading-4 text-foreground opacity-70">{label("additionalHint")}</Text>
                <If when={errors().primary || errors().additional}>
                  <Text accessibilityLiveRegion="assertive" class="mt-2 text-base leading-6 text-red-500">{label("invalidPorts")}</Text>
                </If>
              </Block>
              </If>
              <Block title={label("environment")}>
                <Mode id="project-env-mode" items={["none", "specify", "file"]} value={draft().envVarType} disabled={busy()}
                  change={(v) => { if (v === "none" || v === "specify" || v === "file") update({ envVarType: v }) }} />
                <If when={draft().envVarType === "specify"}>
                  <View class="mt-4 pb-[6px]">
                    <FormInput composition={composing.set} multiline id="project-env" placeholder={label("envTips")} value={draft().envVar}
                      change={(envVar) => update({ envVar })} disabled={busy()} />
                  </View>
                </If>
                <If when={draft().envVarType === "file"}>
                  <View class="mt-4 flex-row items-end">
                    <View class="min-w-0 flex-1">
                      <FormInput composition={composing.set} id="project-env-file" placeholder={label("fileTips")} value={draft().envFile}
                        change={(envFile) => update({ envFile })} disabled={busy()} />
                    </View>
                    <Browse id="project-env-choose" disabled={busy()} choose={() => void choose("envFile")} />
                  </View>
                </If>
              </Block>
              <If when={!presets?.config}>
              <FileEntries composition={composing.set} id="project-config" root={draft().path.trim()} kind="configPath" pick={(i) => void pickEntry("configPath", i)}
                files={draft().configPath} set={(configPath) => update({ configPath })} disabled={busy()} />
              </If>
              <If when={!presets} else={
                <If when={platform.os !== "windows"}>
                  <Block title={label("sudo")}>
                    <CheckLine standalone id="project-sudo" title={label("sudo")} value={draft().isSudo} disabled={busy()}
                      change={() => update({ isSudo: !draft().isSudo })} />
                  </Block>
                </If>
              }>
              <FileEntries composition={composing.set} id="project-log" root={draft().path.trim()} kind="logPath" pick={(i) => void pickEntry("logPath", i)}
                files={draft().logPath} set={(logPath) => update({ logPath })} disabled={busy()} />
              <Block title={label("pid")}>
                <View class="flex-row items-end">
                  <View class="min-w-0 flex-1">
                    <FormInput composition={composing.set} id="project-pid" placeholder={label("pid")} value={draft().pidPath}
                      change={(pidPath) => update({ pidPath })} disabled={busy()} />
                  </View>
                  <Browse id="project-pid-choose" disabled={busy()} choose={() => void choose("pidPath")} />
                </View>
              </Block>
              </If>
            </If>
          </View>
        </Scroll>
      </View>
    </Sheet>
  )
}
