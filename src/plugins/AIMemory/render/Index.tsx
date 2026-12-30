// FlyEnv c39c72d plugins/ai-memory/render/Index.vue
import { cleanup, computed, effect, Image, reduceMotion, signal, Text, untracked, View } from "nsh"
import { Button, Checkbox, Input, Select } from "nsh/base"
import { Segments } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import type { MemoryView, SearchHit } from "../shared"
import { MemoryT as T } from "./lang"
import { MemoryManager as manager } from "./manager"
import type { MemoryTarget } from "./controller"
import { memoryProjectSelection } from "./presentation"
import { Universe, plain } from "./MemoryUniverse"
import { Maintenance } from "./maintenance/Index"
import { Editor, Archive, Operation, writeBlocked } from "./editor/Index"
import { Detail } from "./Detail"
import { Calls } from "./calls/Index"
import { Connect } from "./connect/Index"
import Search from "./Search.svg"
import Plus from "../../../../assets/icons/element-plus/Plus.svg"
import Refresh from "../../../../assets/icons/element-plus/Refresh.svg"

const field =
  "h-8 min-w-0 border border-memory-stroke/20 rounded px-[11px] bg-memory-panel text-sm text-memory-hint"
const subtle = "text-xs text-memory-muted"
const tabs = ["memories", "connect", "maintenance", "calls"]
const tab = signal("memories")
export function MemoryPage() {
  let open = true
  const operation = signal<string>()
  const scope = signal("global"),
    path = signal(""),
    query = signal("")
  const independent = signal(false),
    selected = signal<SearchHit | undefined>(undefined)
  const edit = signal<{ target: MemoryTarget; current?: MemoryView } | undefined>(undefined)
  const archive = signal<MemoryView | undefined>(undefined)
  const project = () => manager.projectsResult?.data?.find((p) => p.projectId === scope())
  const unresolved = () => !["global", "path"].includes(scope()) && !project()
  const valid = () => (scope() === "path" ? !!path().trim() : !unresolved())
  const target = (): MemoryTarget =>
    scope() === "global"
      ? { scope: "global" }
      : scope() === "path"
        ? { scope: "project", project_path: path().trim() }
        : { projectId: scope() }
  const label = () => (scope() === "global" ? T("global") : project()?.name || T("project"))
  const directory = () => (scope() === "path" ? path().trim() : (project()?.project_path ?? ""))
  const hits = computed(() => manager.searchResult?.data?.results ?? [])
  const detailTarget = signal<MemoryTarget>({ scope: "global" })
  function close() {
    selected.set(undefined)
    manager.clearDetail()
  }
  function search(fresh = false) {
    close()
    if (!valid()) {
      manager.clearSearch()
      return
    }
    void manager.search(target(), { queries: query().trim() ? [query().trim()] : [] }, true, fresh)
  }
  async function load(fresh = false) {
    await manager.loadProjects(fresh)
    if (open && tab() === "memories") search(fresh)
  }
  function refresh() {
    void load(true)
  }
  function saved() {
    close()
    refresh()
  }
  function choose(id: string) {
    scope.set(id)
    independent.set(false)
    close()
    if (!valid()) {
      manager.clearSearch()
      return
    }
    void manager.savePreference(target())
    void load()
  }
  function select(hit: SearchHit) {
    operation.set(undefined)
    selected.set(hit)
    detailTarget.set(hit.scope === "global" ? { scope: "global" } : { projectId: hit.projectId! })
    void manager.get(detailTarget(), hit.id)
  }
  function change(id: string) {
    close()
    tab.set(id)
    if (id === "memories") void load()
  }
  let previous = manager.projectsResult
  effect(() => {
    const result = manager.projectsResult
    untracked(() => {
      const key = scope()
      if (!["global", "path"].includes(key)) {
        const next = memoryProjectSelection(result, key)
        if (key !== next) {
          scope.set(next)
          if (tab() === "memories") search()
          else close()
        } else if (
          result?.outcome === "success" &&
          project() &&
          !previous?.data?.some((item) => item.projectId === key) &&
          tab() === "memories"
        )
          search()
      }
      previous = result
    })
  })
  let last = manager.relinkedProject
  effect(() => {
    const link = manager.relinkedProject
    if (!link || link === last) return
    last = link
    untracked(() => {
      if (scope() === "path" && [link.previousPath, link.selectedPath].includes(path().trim())) {
        scope.set(link.projectId)
        path.set("")
      }
      if (link.mergedProjectIds?.includes(scope())) scope.set(link.projectId)
      if (tab() === "memories") refresh()
    })
  })
  manager.clearDetail()
  void manager.initialize().then(() => {
    if (!open) return
    const t = manager.preferredTarget
    if ("projectId" in t) scope.set(t.projectId)
    else if (t.scope === "project") {
      scope.set("path")
      path.set(t.project_path)
    }
    if (tab() === "memories") void load()
  })
  cleanup(() => {
    open = false
  })
  const options = () => [
    { value: "global", title: T("global") },
    ...(unresolved()
      ? [
          {
            value: scope(),
            title: T(manager.projectsBusy ? "projectSelectionLoading" : "projectSelectionUnavailable"),
            disabled: true,
          },
        ]
      : []),
    ...(manager.projectsResult?.data ?? []).map((p) => ({ value: p.projectId, title: p.name })),
    { value: "path", title: T("newProject") },
  ]
  function toolbar() {
    return (
      <View class="flex-row items-center gap-2.5">
        <Select
          testID="memory-scope"
          value={scope()}
          items={options()}
          onChange={(e) => {
            if (e.value) choose(e.value)
          }}
          accessibilityLabel={T("project")}
          popupClass="rounded-md border border-border bg-popover p-1"
          itemClass="rounded px-3 py-2 text-sm text-foreground focus:bg-accent"
          renderItem={(item) => (
            <View class="min-w-0 gap-0.5">
              <Text class="text-sm text-foreground">{item.title}</Text>
              <If when={!!manager.projectsResult?.data?.some((o) => o.projectId === item.value)}>
                <Text class="text-[11px] text-muted-foreground" style={{ numberOfLines: 1 }}>
                  {manager.projectsResult?.data?.find((o) => o.projectId === item.value)?.project_path ?? ""}
                </Text>
              </If>
            </View>
          )}
          trigger={
            <View class={field + " w-[210px] flex-row items-center justify-between"}>
              <Text class="text-sm text-memory-hint flex-1" style={{ numberOfLines: 1 }}>
                {options().find((o) => o.value === scope())?.title ?? ""}
              </Text>
              <Text class={subtle}>⌄</Text>
            </View>
          }
        />
        <Input
          testID="memory-query"
          class={field + " flex-1"}
          placeholder={T("query")}
          value={query()}
          autoCapitalize="none"
          autoCorrect={false}
          onChange={({ value }) => {
            query.set(value)
            if (!value) void load()
          }}
          onSubmit={() => void load()}
        />
        <Button
          testID="memory-search"
          accessibilityLabel={T("search")}
          class={plain + " " + field + " w-9"}
          disabled={manager.searchBusy}
          onPress={() => void load()}
        >
          <Image class="size-3.5 tint-memory-hint" src={manager.searchBusy ? icon("Loading") : Search} />
        </Button>
        <Button
          testID="memory-refresh"
          accessibilityLabel={T("refresh")}
          class={plain + " " + field + " w-9"}
          busy={manager.projectsBusy || manager.searchBusy}
          disabled={manager.projectsBusy || manager.searchBusy}
          onPress={refresh}
        >
          <Image
            class={"size-3.5 tint-memory-hint" +
              ((manager.searchBusy || manager.projectsBusy) && !reduceMotion() ? " animate-spin" : "")}
            src={Refresh}
          />
        </Button>
        <Button
          testID="memory-new"
          accessibilityLabel={T("newMemory")}
          class={plain + " h-8 w-9 bg-memory-stroke disabled:opacity-50"}
          disabled={!valid() || writeBlocked()}
          onPress={() => edit.set({ target: target() })}
        >
          <Image class="size-4 tint-memory-soft" src={Plus} />
        </Button>
      </View>
    )
  }
  const openPath = (value: string) => {
    path.set(value)
    choose("path")
  }
  function notices() {
    return (
      <View class="gap-2">
        <If when={scope() === "path"}>
          <View class="gap-2 flex-row items-center">
            <Input
              testID="memory-project-path"
              class={field + " flex-1"}
              value={path()}
              placeholder={T("projectPath")}
              autoCapitalize="none"
              onChange={(e) => path.set(e.value)}
              onSubmit={() => choose("path")}
            />
            <Button
              testID="memory-choose"
              disabled={manager.actions["project:choose"]?.status === "running"}
              class={plain + " " + field}
              onPress={() =>
                void manager.chooseProject().then((value) => {
                  if (open && value) openPath(value)
                })
              }
            >
              <Text class={subtle}>{T("chooseDirectory")}</Text>
            </Button>
            <Button class={plain + " " + field} disabled={!valid()} onPress={() => choose("path")}>
              <Text class={subtle}>{T("openProject")}</Text>
            </Button>
          </View>
          <If
            when={
              manager.actions["project:choose"]?.result?.success === false &&
              !manager.actions["project:choose"]?.result?.cancelled
            }
          >
            <Text class="text-sm text-memory-danger">{T("directory_unavailable")}</Text>
          </If>
        </If>
        <If when={!!manager.projectsResult?.error_code}>
          <Text class="text-sm text-memory-danger">{T(manager.projectsResult?.error_code ?? "")}</Text>
        </If>
        <If when={!!project() && project()?.path_status !== "available"}>
          <Text class="text-sm text-memory-gold">{T("missing")}</Text>
        </If>
        <If when={!!manager.searchResult?.error_code}>
          <Text class="text-sm text-memory-danger">{T(manager.searchResult?.error_code ?? "")}</Text>
        </If>
        <If when={!!manager.searchResult?.data?.unregistered}>
          <Text class={subtle}>{T("unregistered")}</Text>
          <Each of={manager.searchResult?.data?.project_candidates ?? []} key={(c) => c.project_path}>
            {(c) => (
              <Button class={plain + " h-7"} onPress={() => openPath(c().project_path)}>
                <Text class="text-sm text-memory-gold">{c().name + " · " + c().project_path}</Text>
              </Button>
            )}
          </Each>
          <If when={!!manager.searchResult?.data?.project_candidates?.length}>
            <Checkbox
              checked={independent()}
              onChange={(e) => independent.set(e.checked === true)}
              accessibilityLabel={T("independent")}
              class="flex-row items-center gap-2"
              indicatorClass="size-3.5 border border-memory-stroke rounded-sm checked:bg-memory-gold items-center justify-center"
              indicator={<Text class="text-[11px] text-memory-on-gold">{independent() ? "✓" : ""}</Text>}
            >
              <Text class="text-sm text-memory-hint flex-1">{T("independent")}</Text>
            </Checkbox>
          </If>
        </If>
        <If when={!!manager.searchResult?.warnings?.length}>
          <Text class="text-sm text-memory-gold">
            {[T("searchPartial"), ...(manager.searchResult?.warnings ?? []).map((w) => T(w.code))].join("\n")}
          </Text>
        </If>
        <If when={!edit() && !archive()}>
          <Operation global onResolved={refresh} />
        </If>
      </View>
    )
  }
  return (
    <View testID="ai-memory-page" class="flex-1 min-h-0 gap-5">
      <Segments
        id="memory-tabs"
        value={tab()}
        items={tabs.map((value) => ({ value, title: T(value === "connect" ? "connectAgent" : value) }))}
        onChange={change}
      />
      <If when={tab() === "calls"}>
        <Calls />
      </If>
      <If when={tab() === "connect"}>
        <Connect />
      </If>
      <If when={tab() === "maintenance"}>
        <Maintenance />
      </If>
      <If when={tab() === "memories"}>
        <Universe
          memories={hits()}
          selected={selected()}
          busy={manager.searchBusy}
          label={label()}
          toolbar={toolbar}
          notices={notices}
          select={select}
          heading={() => (
            <If when={!!directory()}>
              <Button
                class={plain + " size-6"}
                disabled={manager.actions["project:open:" + directory()]?.status === "running"}
                accessibilityLabel={T("openFolder")}
                onPress={() => void manager.openProjectDirectory(directory())}
              >
                <Image class="size-4 tint-memory-gold" src={icon("folder")} />
              </Button>
              <Button
                class={plain + " size-6"}
                disabled={manager.actions["project:terminal:" + directory()]?.status === "running"}
                accessibilityLabel={T("openTerminal")}
                onPress={() => void manager.openProjectTerminal(directory())}
              >
                <Text class="text-memory-gold text-sm">{"›_"}</Text>
              </Button>
            </If>
          )}
          empty={() => (
            <>
              <Text class="text-xs text-center leading-[21.6px] text-memory-muted">
                {T(manager.searchResult?.error_code ? "loadFailed" : "empty")}
              </Text>
              <Text class="text-xs text-center leading-[21.6px] text-memory-muted">{T("emptyHelp")}</Text>
              <Button
                testID="memory-connect-empty"
                class={plain + " h-6 px-2 border border-memory-stroke/30"}
                onPress={() => change("connect")}
              >
                <Text class="text-xs text-memory-hint">{T("connectAgent")}</Text>
              </Button>
            </>
          )}
          detail={(count, compact) => (
            <Detail
              compact={compact}
              operation={operation()}
              onRequest={(id) => operation.set(id)}
              showOperation={!edit() && !archive()}
              target={detailTarget()}
              count={count}
              close={close}
              refresh={saved}
              edit={(current) => edit.set({ target: detailTarget(), current })}
              archive={(current) => archive.set(current)}
            />
          )}
        />
      </If>
      <If when={!!edit()}>
        <Editor
          target={edit()!.target}
          current={edit()?.current}
          independent={independent()}
          onClose={() => edit.set(undefined)}
          onSaved={saved}
        />
      </If>
      <If when={!!archive()}>
        <Archive
          target={detailTarget()}
          current={archive()!}
          onClose={() => archive.set(undefined)}
          onSaved={saved}
        />
      </If>
    </View>
  )
}
