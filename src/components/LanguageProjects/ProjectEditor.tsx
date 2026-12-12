import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { Action, ChoiceField, confirm, Field, font, Segments, Toggle } from "../UI/index"
import { fail } from "../../core/Notification"
import { t } from "../../lang/index"
import type { LanguageProject, ProjectFile } from "./Wire"
import { runtimeSelection } from "./RuntimeSelection"
import type { ProjectStore } from "./ProjectStore"

const translated = (name: string) => t("languageProjects." + name)

function TextEntry(p: {
  label: string
  id: string
  value: string
  change: (text: string) => void
  disabled: boolean
}) {
  return (
    <View class="gap-1">
      <Text class={font}>{p.label}</Text>
      <Field id={p.id} value={p.value} onChange={p.change} placeholder={p.label} disabled={p.disabled} />
    </View>
  )
}

function FileEntries(p: {
  label: string
  id: string
  root: string
  moduleId: string
  kind: "configPath" | "logPath"
  files: ProjectFile[]
  set: (items: ProjectFile[]) => void
  disabled: boolean
}) {
  const replace = (index: number, patch: Partial<ProjectFile>) =>
    p.set(p.files.map((file, i) => (i === index ? { ...file, ...patch } : file)))
  let active = true
  const choosing = signal(false)
  cleanup(() => { active = false })
  const pick = async (index: number) => {
    const before = p.files[index], project = p.root
    if (!project || !before || choosing() || p.disabled) return
    choosing.set(true)
    try {
      const file = await FlyEnv.chooseProjectFile(p.moduleId, project, p.kind)
      if (active && file && !p.disabled && p.root === project && p.files[index] === before) {
        replace(index, { ...file, name: before.name || file.path.split(/[\\/]/).pop() || "" })
      }
    } catch (error) {
      if (active) fail(error)
    } finally {
      if (active) choosing.set(false)
    }
  }
  return (
    <View class="gap-2">
      <Text class={font}>{p.label}</Text>
      <Each of={p.files}>
        {(file, index) => (
          <View class="gap-1">
            <Field
              id={p.id + "-name-" + index()}
              placeholder={translated("name")}
              value={file().name}
              disabled={p.disabled}
              onChange={(name) => replace(index(), { name })}
            />
            <Field
              id={p.id + "-path-" + index()}
              placeholder={translated("filePath")}
              value={file().path}
              disabled={p.disabled}
              onChange={(path) => replace(index(), { path, selection: undefined })}
            />
            <Action id={p.id + "-choose-" + index()} label={translated("chooseFile")}
              disabled={p.disabled || choosing() || !p.root} onPress={() => void pick(index())} />
            <Action
              label={t("remove")}
              disabled={p.disabled}
              onPress={() => p.set(p.files.filter((_, i) => i !== index()))}
            />
          </View>
        )}
      </Each>
      <Action
        label={translated("addFile")}
        disabled={p.disabled}
        onPress={() => p.set([...p.files, { name: "", path: "" }])}
      />
    </View>
  )
}

export function ProjectEditor(p: {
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
  const draft = signal({ ...p.project }),
    revision = signal(p.revision),
    advanced = signal(false),
    message = signal("")
  const primary = signal(String(p.project.projectPort)),
    additional = signal(p.project.additionalProjectPorts.join(", "))
  const choosing = signal(false)
  let active = true,
    pathGeneration = 0
  cleanup(() => {
    active = false
  })
  const update = (change: Partial<LanguageProject>) => {
    if (p.store.busy()) return
    p.touched()
    message.set("")
    draft.update((item) => ({ ...item, ...change }))
  }
  const pathChanged = (path: string) => {
    pathGeneration++
    update({ path })
  }
  const choose = async () => {
    if (choosing() || p.store.busy()) return
    choosing.set(true)
    const generation = pathGeneration
    try {
      const path = await FlyEnv.chooseProjectDirectory()
      if (active && path && generation === pathGeneration) pathChanged(path)
    } catch (error) {
      if (active) message.set(String(error))
    } finally {
      if (active) choosing.set(false)
    }
  }
  const bind = (path: string) => {
    const item = p.installations().find((item) => item.bin === path)
    if (!path || item)
      update({
        binBin: item?.bin ?? "",
        binVersion: item?.version ?? "",
        binPath: item?.installDir ?? "",
      })
  }
  const save = async () => {
    let item = draft()
    if (!item.path.trim()) {
      message.set(translated("required"))
      return
    }
    if (item.isService) {
      if (!(item.commandType === "command" ? item.runCommand : item.runFile).trim()) {
        message.set(translated("commandRequired"))
        return
      }
      const more = additional().trim()
        ? additional()
            .split(/[,，]/)
            .map((v) => v.trim())
        : []
      const values = [primary().trim(), ...more]
      const ports = values.map(Number)
      if (
        values.some((v) => !/^\d+$/.test(v)) ||
        ports.some((v) => v < 1 || v > 65535) ||
        new Set(ports).size !== ports.length
      ) {
        message.set(translated("invalidPorts"))
        return
      }
      item = { ...item, projectPort: ports[0]!, additionalProjectPorts: ports.slice(1) }
    }
    message.set("")
    if ((await p.store.save(revision(), item)) && active) p.close()
  }
  const reload = async () => {
    if (!(await confirm(translated("reload"), translated("replace"))) || !active) return
    if (!(await p.store.load(true)) || !active) return
    const saved = p.store.snapshot()!
    const fresh = saved.items.find((item) => item.id === draft().id)
    if (draft().id && !fresh) {
      p.close()
      return
    }
    if (fresh) {
      pathGeneration++
      draft.set({ ...fresh })
      primary.set(String(fresh.projectPort))
      additional.set(fresh.additionalProjectPorts.join(", "))
    }
    message.set("")
    revision.set(saved.revision)
  }
  const busy = () => p.store.busy()
  const label = () => translated(draft().id ? "edit" : "add")
  return (
    <Dialog
      open
      onOpenChange={(value) => {
        if (!value && !busy()) p.close()
      }}
      accessibilityLabel={label()}
      backdropClass="bg-overlay"
      class="m-auto rounded-lg border border-border bg-card p-4"
      style={{
        width: Math.min(590, windowSize().width - 32),
        height: Math.min(710, windowSize().height - 48),
      }}
    >
      <View class="flex-1 min-h-0 gap-3">
        <Text class="text-lg font-semibold text-foreground">{label()}</Text>
        <Segments
          items={[
            { value: "basic", title: translated("basic") },
            { value: "advanced", title: translated("advanced") },
          ]}
          value={advanced() ? "advanced" : "basic"}
          onChange={(v) => advanced.set(v === "advanced")}
        />
        <Scroll testID="project-editor-fields" class="flex-1 min-h-0">
          <If
            when={!advanced()}
            else={
              <View class="gap-3">
                <TextEntry
                  label={translated("pid")}
                  id="project-pid"
                  value={draft().pidPath}
                  change={(pidPath) => update({ pidPath })}
                  disabled={busy()}
                />
                <ChoiceField
                  label={translated("environment")}
                  value={draft().envVarType}
                  items={[
                    { value: "none", title: translated("none") },
                    { value: "specify", title: translated("values") },
                    { value: "file", title: translated("envFile") },
                  ]}
                  onChange={(v) => {
                    if (v === "none" || v === "specify" || v === "file") update({ envVarType: v })
                  }}
                  disabled={busy()}
                />
                <If when={draft().envVarType === "specify"}>
                  <TextEntry
                    label={translated("environment")}
                    id="project-env"
                    value={draft().envVar}
                    change={(envVar) => update({ envVar })}
                    disabled={busy()}
                  />
                </If>
                <If when={draft().envVarType === "file"}>
                  <TextEntry
                    label={translated("envFile")}
                    id="project-env-file"
                    value={draft().envFile}
                    change={(envFile) => update({ envFile })}
                    disabled={busy()}
                  />
                </If>
                <View class="flex-row items-center gap-2">
                  <Toggle
                    label={translated("sudo")}
                    checked={draft().isSudo}
                    disabled={busy()}
                    onChange={() => update({ isSudo: !draft().isSudo })}
                  />
                  <Text class={font}>{translated("sudo")}</Text>
                </View>
                <View class="flex-row items-center gap-2">
                  <Toggle
                    label={translated("terminal")}
                    checked={draft().runInTerminal}
                    disabled={busy()}
                    onChange={() => update({ runInTerminal: !draft().runInTerminal })}
                  />
                  <Text class={font}>{translated("terminal")}</Text>
                </View>
                <FileEntries
                  id="project-config"
                  root={draft().path} moduleId={p.moduleId} kind="configPath"
                  label={translated("config")}
                  files={draft().configPath}
                  set={(configPath) => update({ configPath })}
                  disabled={busy()}
                />
                <FileEntries
                  id="project-log"
                  root={draft().path} moduleId={p.moduleId} kind="logPath"
                  label={translated("log")}
                  files={draft().logPath}
                  set={(logPath) => update({ logPath })}
                  disabled={busy()}
                />
              </View>
            }
          >
            <View class="gap-3">
              <View class="flex-row items-end gap-2">
                <View class="min-w-0 flex-1">
                  <TextEntry
                    label={translated("directory")}
                    id="project-directory"
                    value={draft().path}
                    change={pathChanged}
                    disabled={busy()}
                  />
                </View>
                <Action
                  label={translated("choose")}
                  id="project-choose"
                  disabled={busy() || choosing()}
                  onPress={() => void choose()}
                />
              </View>
              <TextEntry
                label={translated("comment")}
                id="project-comment"
                value={draft().comment}
                change={(comment) => update({ comment })}
                disabled={busy()}
              />
              <Text class={font}>{p.runtimeLabel}</Text>
              <If when={!!p.scanError()}>
                <View class="flex-row items-center gap-2">
                  <Text class="flex-1 text-sm text-destructive">{p.scanError()}</Text>
                  <Action label={t("retry")} onPress={() => void p.retryScan()} disabled={busy()} />
                </View>
              </If>
              <ChoiceField
                id="project-runtime"
                fill
                label={p.runtimeLabel}
                value={runtimeSelection(draft(), p.installations())}
                disabled={busy()}
                items={[
                  { value: "default", title: translated("unbound") },
                  ...p
                    .installations()
                    .map((item) => ({ value: item.bin, title: item.version + " · " + item.bin })),
                ]}
                onChange={(value) => bind(value === "default" ? "" : value)}
              />
              <View class="flex-row items-center gap-2">
                <Toggle
                  id="project-service"
                  label={translated("service")}
                  checked={draft().isService}
                  disabled={busy()}
                  onChange={() => update({ isService: !draft().isService })}
                />
                <Text class={font}>{translated("service")}</Text>
              </View>
              <If when={draft().isService}>
                <View class="gap-3">
                  <ChoiceField
                    label={translated("mode")}
                    value={draft().commandType}
                    disabled={busy()}
                    items={[
                      { value: "command", title: translated("command") },
                      { value: "file", title: translated("file") },
                    ]}
                    onChange={(v) => {
                      if (v === "command" || v === "file") update({ commandType: v })
                    }}
                  />
                  <If
                    when={draft().commandType === "file"}
                    else={
                      <TextEntry
                        label={translated("runCommand")}
                        id="project-command"
                        value={draft().runCommand}
                        change={(runCommand) => update({ runCommand })}
                        disabled={busy()}
                      />
                    }
                  >
                    <TextEntry
                      label={translated("runFile")}
                      id="project-file"
                      value={draft().runFile}
                      change={(runFile) => update({ runFile })}
                      disabled={busy()}
                    />
                  </If>
                  <View class="flex-row gap-3">
                    <View class="w-28">
                      <TextEntry
                        label={translated("port")}
                        id="project-port"
                        value={primary()}
                        change={(v) => {
                          p.touched()
                          primary.set(v)
                        }}
                        disabled={busy()}
                      />
                    </View>
                    <View class="flex-1 min-w-0">
                      <TextEntry
                        label={translated("morePorts")}
                        id="project-more-ports"
                        value={additional()}
                        change={(v) => {
                          p.touched()
                          additional.set(v)
                        }}
                        disabled={busy()}
                      />
                    </View>
                  </View>
                </View>
              </If>
            </View>
          </If>
        </Scroll>
        <If when={!!message() || !!p.store.error()}>
          <Text accessibilityLiveRegion="assertive" class="text-sm text-destructive">
            {message() || p.store.error()}
          </Text>
        </If>
        <View class="flex-row flex-wrap justify-end gap-2">
          <If when={!!p.store.error()}>
            <Action
              id="project-reload"
              label={translated("reload")}
              onPress={() => void reload()}
              disabled={busy()}
            />
          </If>
          <Action id="project-cancel" label={t("cancel")} onPress={p.close} disabled={busy()} />
          <Action
            id="project-save"
            label={t("save")}
            primary
            onPress={() => void save()}
            disabled={busy() || choosing()}
          />
        </View>
      </View>
    </Dialog>
  )
}
