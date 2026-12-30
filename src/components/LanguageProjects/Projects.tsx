import { cleanup, computed, effect, Image, platform, Scroll, signal, Text, View, type JSX } from "nsh"
import { Button, Input, Tooltip } from "nsh/base"
import { fail, notify } from "../../core/Notification"
import { Action, confirm, Glyph, IconButton, panel } from "../UI/index"
import { icon } from "../UI/icons"
import type { Installation } from "../../bridge"
import { hasActiveLicense } from "../../store/License"
import { t } from "../../lang/index"
import { newProject, ProjectStore } from "./ProjectStore"
import { ProjectFileDrawer, type ProjectFileClient } from "./ProjectFiles"
import type { ProjectDocuments } from "./ProjectDocuments"
import { ProjectEditor, type LaunchPresets } from "./ProjectEditor"
import type { ProjectRuns } from "./ProjectRuns"
import { ProjectHeader, ProjectRow } from "./ProjectRow"
import type { LanguageProject, ProjectOpenTarget } from "./Wire"
import "./lang"

const label = (name: string) => t("languageProjects." + name)

export type HeaderAction = {
  id: string
  title: () => string
  icon: string
  render: (store: ProjectStore, close: () => void) => JSX.Element
}

export type RowAction = {
  replaceEdit?: boolean
  id: string
  title: string
  icon: string
  render: (id: string, close: () => void, store: ProjectStore) => JSX.Element
}

export type ProjectsProps = {
  openLicense: () => void
  editor?: ProjectOpenTarget
  open: (revision: string, id: string, target: ProjectOpenTarget) => Promise<boolean>
  store: ProjectStore
  files: ProjectDocuments
  client: ProjectFileClient
  runs: ProjectRuns
  moduleId: string
  runtimeProjects?: boolean
  title: string
  runtimeLabel: string
  headerAction?: HeaderAction
  rowAction?: RowAction
  presets?: LaunchPresets
  interactiveSudo?: boolean
  scanError: () => string
  installations: () => Installation[]
  scan: () => Promise<boolean>
  dirty: (value: boolean) => void
}

export function Projects(p: ProjectsProps) {
  const search = p.store.search,
    draft = signal<{ project: LanguageProject; revision: string } | undefined>(undefined)
  const notice = signal(""),
    pendingRemove = signal(false),
    width = signal(882)
  const reloading = signal(false)
  const quick = signal<{ id: string; revision: string } | undefined>(undefined)
  const creating = signal(false)
  const extra = signal("")
  const activeMenu = signal("")
  const order = signal<{ id: string; index: number; revision: string } | undefined>(undefined)
  const runtime = p.runtimeProjects && platform.os === "macos"
  const grid = computed(() => Math.max(940, width() - 2))
  const pathWidth = computed(() => Math.ceil((grid() - 780) / 2))
  let active = true
  cleanup(() => {
    active = false
    p.dirty(false)
  })
  void p.store.load()
  // Search and drag previews do not change the number of registered projects.
  const atLimit = computed(() => (p.store.snapshot()?.items.length ?? 0) >= 3)
  const licensed = signal<boolean | undefined>(undefined)
  const locked = () => atLimit() && licensed() === false
  let licenseRead = 0
  const refreshLicense = () => {
    const request = ++licenseRead
    licensed.set(undefined)
    if (!atLimit()) return
    const current = () => active && request === licenseRead
    void hasActiveLicense().then(
      (value) => { if (current()) licensed.set(value) },
      (error) => {
        if (!current()) return
        licensed.set(false)
        fail(error)
      },
    )
  }
  effect(refreshLicense)
  const rows = computed(() => {
    const saved = p.store.snapshot()
    const items = saved?.items ?? []
    const move = order()
    if (!move || move.revision !== saved?.revision) return items
    const from = items.findIndex((item) => item.id === move.id)
    if (from < 0 || from === move.index) return items
    const next = items.slice()
    next.splice(move.index, 0, ...next.splice(from, 1))
    return next
  })
  const items = computed(() => {
    const query = search().trim()
    return rows().filter(
      (item) => !query || [item.path, item.comment, item.binVersion].some((text) => text.includes(query)),
    )
  })
  const finish = () => {
    const move = order()
    if (!move) return
    const saved = p.store.snapshot()
    if (saved?.revision === move.revision && saved.items[move.index]?.id !== move.id)
      void p.store.move(move.revision, move.id, move.index).finally(() => {
        if (active) order.set(undefined)
      })
    else order.set(undefined)
  }
  const cancel = () => {
    notice.set("")
    quick.set(undefined)
    p.dirty(false)
  }
  const save = async (project: LanguageProject) => {
    const current = quick()
    if (!current || current.id !== project.id || p.store.busy()) return
    if (await p.store.save(current.revision, project)) {
      if (active && quick() === current) cancel()
    }
    void p.runs.refresh()
  }
  const open = (id: string, target: ProjectOpenTarget) => {
    const saved = p.store.snapshot()
    if (saved) void p.open(saved.revision, id, target).catch(fail)
  }
  const close = () => {
    // The entitlement may have changed between opening the form and submitting it.
    if (draft()?.project.id === "" && licensed() === true && atLimit()) refreshLicense()
    draft.set(undefined)
    void p.runs.refresh()
    p.dirty(false)
  }
  const edit = (item?: LanguageProject) => {
    const saved = p.store.snapshot()
    if (!saved || p.store.busy() || pendingRemove()) return
    notice.set("")
    if (!item && saved.items.length >= 3 && !licensed()) {
      if (locked()) p.openLicense()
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
      if ((await confirm(label("remove"), item.path)) && active &&
          await p.store.remove(snapshot.revision, item.id)) {
        // A status read already in flight may have seen the removed child.
        if (p.runs.reading()) await p.runs.refresh()
        await p.runs.refresh()
      }
    } finally {
      if (active) pendingRemove.set(false)
    }
  }
  const disabled = () => !!quick() || p.store.busy() || pendingRemove() || !p.store.snapshot()
  return (
    <View class={panel} onLayout={({ bounds }) => width.set(bounds.size.width)}>
      <View class="h-[59px] flex-row items-center gap-4 border-b border-border px-3">
        <Text class="text-sm text-foreground">{p.title}</Text>
        <View class="h-6 w-[171px] flex-row items-center rounded border border-input bg-card focus-within:border-primary">
          <Input
            testID="project-search"
            value={search()}
            accessibilityLabel={label("search")}
            placeholder={label("search")}
            onChange={({ value }) => search.set(value)}
            disabled={!!quick() || !!order()}
            class="h-[22px] flex-1 px-[7px] text-xs text-foreground placeholder:text-muted-foreground"
          />
          <If when={!!search()}>
            <Button
              testID="project-clear"
              accessibilityLabel={t("clear")}
              disabled={!!quick() || !!order()}
              class="size-[22px] items-center justify-center"
              onPress={() => search.set("")}
            >
              <Glyph name="close" size={12} />
            </Button>
          </If>
        </View>
        <View class="flex-1" />
        <If when={!!p.store.error() || reloading()}>
          <IconButton
            id="project-refresh"
            name="icon_refresh"
            label={t("refresh")}
            loading={reloading()} disabled={reloading() || p.store.busy() || pendingRemove() || !!quick()}
            onPress={() => {
              reloading.set(true)
              void Promise.allSettled([p.store.load(true), p.runs.refresh()])
                .finally(() => reloading.set(false))
            }}
          />
        </If>
        <If when={!!p.headerAction && (!atLimit() || licensed() === true)}>
          <IconButton id={p.headerAction!.id} label={p.headerAction!.title()} name={p.headerAction!.icon}
            size={16} disabled={disabled()} onPress={() => creating.set(true)} />
        </If>
        <Button
          testID="project-add"
          accessibilityLabel={label(locked() ? "limit" : "add")}
          disabled={disabled() || (atLimit() && licensed() === undefined)}
          class="size-[30px] items-center justify-center rounded hover:opacity-70 disabled:opacity-50 focus-visible:outline"
          onPress={() => edit()}
          tooltip={
            <Tooltip placement="right" offset={12} class="rounded bg-foreground px-3 py-1">
              <Text class="text-base text-card">{label(locked() ? "limit" : "add")}</Text>
            </Tooltip>
          }
        >
          <Glyph name={locked() ? "lock" : "folder-add"} size={20} />
        </Button>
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
      <Scroll testID="project-scroll" bounces={false} horizontal class="min-h-0 flex-1">
        <View style={{ width: grid() }} class="h-full">
          <ProjectHeader runtime={runtime} linksWidth={300} pathWidth={pathWidth()} />
          <If when={!items().length && !p.store.error() && !p.store.fetching()}>
            <View testID="project-empty" class="h-[60px] items-center justify-center"
              style={runtime ? { width: Math.max(0, width() - 2) } : undefined}>
              <Text class="text-sm text-muted-foreground">
                {label("empty")}
              </Text>
            </View>
          </If>
          <Scroll bounces={false} class="min-h-0 flex-1">
            <Each of={items()} key={(item) => item.id}>
              {(item) => (
                <View>
                  <ProjectRow
                    page={p}
                    activeMenu={activeMenu}
                    item={item()}
                    pathWidth={pathWidth()}
                    linksWidth={300}
                    index={rows().findIndex((row) => row.id === item().id)}
                    count={rows().length}
                    disabled={disabled()}
                    editing={!!quick()}
                    sorting={order()?.id === item().id}
                    quick={quick()?.id === item().id}
                    begin={() => {
                      const saved = p.store.snapshot()
                      if (saved && !disabled() && !order()) {
                        notice.set("")
                        quick.set({ id: item().id, revision: saved.revision })
                        void p.scan()
                      }
                    }}
                    change={() => {
                      notice.set("")
                      p.dirty(true)
                    }}
                    invalid={escape => notify("languageProjects.invalidPorts", undefined, true,
                      undefined, p.runtimeProjects ? escape : undefined)}
                    cancel={cancel}
                    save={(next) => void save(next)}
                    open={(target) => open(item().id, target)}
                    edit={() => edit(item())}
                    extra={() => extra.set(item().id)}
                    remove={() => void remove(item())}
                    preview={(index) => {
                      const saved = p.store.snapshot()
                      if (saved && !disabled())
                        order.set({ id: item().id, index, revision: saved.revision })
                    }}
                    finish={finish}
                  />
                  <If when={!!p.runs.rowError(item().id)}>
                    <Text
                      accessibilityLiveRegion="assertive"
                      class="select-text px-3 py-1 text-xs text-destructive"
                    >
                      {p.runs.rowError(item().id)}
                    </Text>
                  </If>
                </View>
              )}
            </Each>
          </Scroll>
        </View>
      </Scroll>
      <If when={p.store.fetching()}>
        <View class="absolute left-0 right-0 top-[59px] bottom-0 items-center justify-center bg-card/90">
          <Image src={icon("icon_refresh")} class="size-[34px] animate-spin tint-primary" />
        </View>
      </If>
      <If when={creating()}>{p.headerAction?.render(p.store, () => creating.set(false))}</If>
      <If when={!!extra()}>{p.rowAction?.render(extra(), () => extra.set(""), p.store)}</If>
      <ProjectFileDrawer files={p.files} client={p.client} runtimeProjects={p.runtimeProjects} />
      <If when={!!draft()}>
        <ProjectEditor
          presets={p.presets}
          nativePaths={p.runtimeProjects}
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
