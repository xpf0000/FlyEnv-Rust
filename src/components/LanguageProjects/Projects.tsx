import { cleanup, computed, openUrl, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button } from "nsh/base"
import { fail } from "../../core/Notification"
import { Action, confirm, Empty, Field, font, IconButton, panel } from "../UI/index"
import type { Installation } from "../../bridge"
import { t } from "../../lang/index"
import { newProject, ProjectStore } from "./ProjectStore"
import { ProjectFileDrawer, type ProjectFileClient } from "./ProjectFiles"
import type { ProjectDocuments } from "./ProjectDocuments"
import { ProjectEditor } from "./ProjectEditor"
import type { ProjectRuns } from "./ProjectRuns"
import type { LanguageProject } from "./Wire"
import "./lang"

const label = (name: string) => t("languageProjects." + name)

function ProjectLinks(p: { project: LanguageProject }) {
  const expanded = signal(false)
  const ports = computed(() => {
    const seen = new Set<number>()
    const valid = (value: number) => {
      if (!Number.isInteger(value) || value < 1 || value > 65535 || seen.has(value)) return false
      seen.add(value)
      return true
    }
    const primary = valid(p.project.projectPort) ? p.project.projectPort : undefined
    const extra = p.project.additionalProjectPorts.filter(valid)
    return {
      primary,
      extra,
      invalid: !primary || extra.length !== p.project.additionalProjectPorts.length,
    }
  })
  const link = (port: number) => {
    const url = "http://127.0.0.1:" + port
    return (
      <Button
        testID={"project-link-" + p.project.id + "-" + port}
        accessibilityLabel={url}
        onPress={() => void openUrl(url).catch(fail)}
        class="h-7 justify-center rounded focus-visible:outline"
      >
        <Text class="text-xs text-primary">{url}</Text>
      </Button>
    )
  }
  return (
    <If when={p.project.isService} else={<Text class={font}>—</Text>}>
      <View class="items-start gap-1">
        <Each of={ports().primary ? [ports().primary!] : []}>{(port) => link(port())}</Each>
        <If when={ports().extra.length > 0}>
          <Action
            id={"project-ports-" + p.project.id}
            label={(expanded() ? "−" : "+") + ports().extra.length}
            onPress={() => expanded.set(!expanded())}
          />
          <If when={expanded()}>
            <Each of={ports().extra} key={(port) => port}>
              {(port) => link(port())}
            </Each>
          </If>
        </If>
        <If when={ports().invalid}>
          <Text class="text-xs text-destructive">{label("storedPorts")}</Text>
        </If>
      </View>
    </If>
  )
}

export function Projects(p: {
  store: ProjectStore
  files: ProjectDocuments
  client: ProjectFileClient
  runs: ProjectRuns
  moduleId: string
  title: string
  runtimeLabel: string
  rowAction?: (id: string) => JSX.Element
  scanError: () => string
  installations: () => Installation[]
  scan: () => Promise<boolean>
  dirty: (value: boolean) => void
}) {
  const search = signal(""),
    draft = signal<{ project: LanguageProject; revision: string } | undefined>(undefined)
  const notice = signal(""),
    pendingRemove = signal(false),
    width = signal(800)
  let active = true
  cleanup(() => {
    active = false
    p.dirty(false)
  })
  void p.store.load()
  const items = computed(() => {
    const query = search().trim()
    return (
      p.store
        .snapshot()
        ?.items.filter(
          (item) =>
            !query || [item.path, item.comment, item.binVersion].some((text) => text.includes(query)),
        ) ?? []
    )
  })
  const close = () => {
    draft.set(undefined)
    p.dirty(false)
  }
  const edit = (item?: LanguageProject) => {
    const saved = p.store.snapshot()
    if (!saved || p.store.busy() || pendingRemove()) return
    notice.set("")
    if (!item && saved.items.length >= 3) {
      notice.set(label("limit"))
      return
    }
    p.store.error.set("")
    draft.set({ project: item ?? newProject(), revision: saved.revision })
    void p.scan()
  }
  const remove = async (item: LanguageProject) => {
    const snapshot = p.store.snapshot()
    if (!snapshot || p.store.busy() || pendingRemove()) return
    notice.set("")
    pendingRemove.set(true)
    try {
      if ((await confirm(label("remove"), item.path)) && active)
        await p.store.remove(snapshot.revision, item.id)
    } finally {
      if (active) pendingRemove.set(false)
    }
  }
  const disabled = () => p.store.busy() || pendingRemove() || !p.store.snapshot()
  return (
    <View class={panel} onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <View class="flex-row flex-wrap items-center gap-3 border-b border-border p-3">
        <Text class="text-base font-semibold text-foreground">{p.title}</Text>
        <View class="min-w-[140px] flex-1">
          <Field
            id="project-search"
            value={search()}
            placeholder={label("search")}
            onChange={(v) => search.set(v)}
          />
        </View>
        <IconButton
          id="project-refresh"
          name="icon_refresh"
          label={t("refresh")}
          disabled={p.store.busy() || pendingRemove()}
          onPress={() => {
            void p.store.load(true)
            void p.runs.refresh()
          }}
        />
        <Action id="project-add" label={label("add")} onPress={() => edit()} disabled={disabled()} />
      </View>
      <If when={!!notice() || (!!p.store.error() && !draft())}>
        <Text accessibilityLiveRegion="assertive" class="select-text p-3 text-sm text-destructive">
          {notice() || p.store.error()}
        </Text>
      </If>
      <If when={!!p.runs.error()}>
        <View class="flex-row items-center gap-2 px-3 py-2">
          <Text class="flex-1 text-sm text-destructive">{p.runs.error()}</Text>
          <Action
            id="project-status-retry"
            label={t("retry")}
            onPress={() => void p.runs.refresh()}
            disabled={p.runs.reading()}
          />
        </View>
      </If>
      <Scroll class="min-h-0 flex-1">
        <If
          when={items().length > 0}
          else={
            <If when={!p.store.error()}>
              <Empty
                label={p.store.busy() ? t("loading") : label(search().trim() ? "noMatch" : "empty")}
              />
            </If>
          }
        >
          <If when={width() >= 940}>
            <View class="flex-row items-center gap-2 border-b border-border bg-muted px-3 py-2">
              <Text class={font + " min-w-0 flex-1"}>{label("directory")}</Text>
              <Text class={font + " w-[100px]"}>{label("version")}</Text>
              <Text class={font + " w-[148px]"}>{label("ports")}</Text>
              <Text class={font + " w-[108px]"}>{t("service")}</Text>
              <Text class={font + " w-[248px]"}>{label("actions")}</Text>
            </View>
          </If>
          <Each of={items()} key={(item) => item.id}>
            {(item) => (
              <View
                testID={"project-row-" + item().id}
                class={
                  (width() >= 940 ? "flex-row items-center " : "") +
                  "min-h-[59px] gap-2 border-b border-border px-3 py-2"
                }
              >
                <View class="min-w-0 flex-1 gap-1">
                  <Text class={font + " select-text"} style={{ numberOfLines: 2 }}>
                    {item().path}
                  </Text>
                  <If when={!!item().comment}>
                    <Text class="select-text text-xs text-muted-foreground">{item().comment}</Text>
                  </If>
                </View>
                <Text class={font + (width() >= 940 ? " w-[100px]" : "")}>
                  {item().binVersion || "—"}
                </Text>
                <View style={{ width: width() >= 940 ? 148 : undefined }}>
                  <ProjectLinks project={item()} />
                </View>
                <View style={{ width: width() >= 940 ? 108 : undefined }}>
                  <If when={item().isService}>
                    <View class="items-start gap-1">
                      <Action
                        id={"project-run-" + item().id}
                        disabled={
                          !!p.runs.pending(item().id) ||
                          (!p.runs.ready() && !p.runs.owned(item().id)) ||
                          p.store.busy()
                        }
                        label={t(
                          p.runs.pending(item().id) === "start"
                            ? "starting"
                            : p.runs.pending(item().id) === "stop"
                              ? "stopping"
                              : p.runs.owned(item().id)
                                ? "stop"
                                : "start",
                        )}
                        onPress={() =>
                          void p.runs.run(item().id, p.runs.owned(item().id) ? "stop" : "start")
                        }
                      />
                      <If when={!!p.runs.state(item().id)?.pid}>
                        <Text class="text-xs text-muted-foreground">
                          PID {p.runs.state(item().id)?.pid}
                        </Text>
                      </If>
                      <If when={!!p.runs.rowError(item().id)}>
                        <Text
                          accessibilityLiveRegion="assertive"
                          class="select-text text-xs text-destructive"
                        >
                          {p.runs.rowError(item().id)}
                        </Text>
                      </If>
                    </View>
                  </If>
                </View>
                <View
                  class="min-w-0 flex-row flex-wrap gap-2"
                  style={{ width: width() >= 940 ? 248 : undefined }}
                >
                  <IconButton id={"project-logs-" + item().id} label={t("accessLog")} name="log"
                    onPress={() => void p.files.open(item().id, "logs")} />
                  <If when={item().configPath.length > 0}>
                    <IconButton id={"project-configs-" + item().id} label={t("config")} name="config"
                      onPress={() => void p.files.open(item().id, "configs")} />
                  </If>
                  {p.rowAction?.(item().id)}
                  <Action
                    id={"project-edit-" + item().id}
                    label={label("editAction")}
                    disabled={disabled()}
                    onPress={() => edit(item())}
                  />
                  <Action
                    id={"project-remove-" + item().id}
                    label={t("remove")}
                    disabled={disabled()}
                    onPress={() => void remove(item())}
                  />
                </View>
              </View>
            )}
          </Each>
        </If>
      </Scroll>
      <ProjectFileDrawer files={p.files} client={p.client} />
      <If when={!!draft()}>
        <ProjectEditor
          moduleId={p.moduleId}
          runtimeLabel={p.runtimeLabel}
          project={draft()!.project}
          revision={draft()!.revision}
          store={p.store}
          installations={p.installations}
          scanError={p.scanError}
          retryScan={p.scan}
          close={close}
          touched={() => p.dirty(true)}
        />
      </If>
    </View>
  )
}
