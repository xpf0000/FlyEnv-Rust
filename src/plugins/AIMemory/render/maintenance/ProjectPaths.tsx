import { Image, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Tip } from "../../../../components/UI"
import { MemoryMaintenance as care } from "./maintenance-manager"
import { MemoryT as T } from "../lang"
import FolderOpened from "../../../../../assets/icons/element-plus/FolderOpened.svg"
import { Action, regular, small, Warnings } from "./Controls"
import { ProjectConflict } from "./ProjectConflict"

const resultLabel = () => {
  const operation = care.relinkOperation
  if (!operation) return ''
  if (operation.stage === 'conflict') return T('projectMergeWaiting')
  if (operation.stage !== 'complete')
    return T(
      operation.stage === 'selecting'
        ? 'maintenanceSelecting'
        : operation.stage === 'confirming'
          ? 'projectRelinkConfirming'
          : 'projectRelinking'
    )
  return T(
    operation.result?.outcome === 'success'
      ? operation.result.data?.merged
        ? 'projectMergeDone'
        : 'projectRelinkDone'
      : operation.result?.error_code || 'project_relink_failed'
  )
}

function RelinkResult() {
  const result = () => care.relinkOperation?.result
  const warning = () => !!result() && result()?.outcome !== "success"
  return <View class={"flex-row items-center gap-3 mt-3.5 py-[11px] px-[13px] border rounded-lg " +
    (warning() ? "border-memory-gold/25 bg-memory-gold/3" : "border-memory-healthy/25 bg-memory-healthy/4")}>
    <View class="flex-1 min-w-0">
      <Text class={regular + "font-medium " + (warning() ? "text-memory-gold" : "text-memory-healthy")}>{resultLabel()}</Text>
      <If when={result()?.data}>
        <Text style={{userSelect:"text"}} class={small + " mt-[5px]"}>{result()?.data?.name + " · " + result()?.data?.project_path}</Text>
      </If>
      <If when={result()?.outcome === "unknown"}>
        <Text class={small + " mt-[5px]"}>{T("projectRelinkUnknownHelp")}</Text>
      </If>
      <Warnings id="relink-warnings" warnings={result()?.warnings?.map(w => w.code) ?? []} />
    </View>
    <If when={result()?.outcome === "unknown"}>
      <Action id="relink-retry" label={T("projectRelinkRetry")} disabled={care.busy} press={() => void care.retryRelink()} />
    </If>
  </View>
}

export function ProjectPaths(p: { compact: boolean }) {
  const showAll = signal(false)
  const projects = () => care.projectsResult?.data || []
  const attention = () => projects().filter(project => project.path_status !== "available")
  const available = () => projects().filter(project => project.path_status === "available")
  const visible = () => showAll() ? [...attention(), ...available()] : attention()
  const notice = () => {
    if (care.projectsResult?.outcome === "failed") return T(care.projectsResult.error_code || "project_list_unavailable")
    if (!care.projectsResult || care.checking) return T("maintenanceLoading")
    if (!projects().length) return T("projectNoMemories")
    return !showAll() && !attention().length ? T("projectAllPathsAvailable") : ""
  }
  return <View class="mt-5 pt-[18px] border-t border-memory-stroke/10">
    <View class="flex-row items-center justify-between gap-4">
      <View class="flex-1 min-w-0">
        <Text class={regular + "font-medium text-memory-text"}>{T("projectDirectories")}</Text>
        <Text class={small + " mt-[5px]"}>{T("projectRelinkHelp")}</Text>
      </View>
      <If when={available().length > 0}>
        <Button testID="memory-show-projects" class="py-[5px] shrink-0 focus-visible:outline" onPress={() => showAll.set(!showAll())}>
          <Text class="text-xs text-memory-gold">{showAll() ? T("projectHideAvailable") : T("projectShowAll") + " · " + projects().length}</Text>
        </Button>
      </If>
    </View>
    <If when={notice()}>
      <Text class={"mt-[5px] text-xs leading-[19.2px] " + (care.projectsResult?.outcome === "failed" ? "text-memory-gold" :
        care.checking || !projects().length ? "text-memory-muted" : "text-memory-healthy")}>{notice()}</Text>
    </If>
    <If when={visible().length > 0}>
      <View class="mt-3">
        <Each of={visible()} key={item => item.projectId}>{project =>
          <View class={"py-[13px] border-b border-memory-soft/5 gap-2 " + (p.compact ? "" : "flex-row items-center")}>
            <View class={"flex-row items-center gap-3 min-w-0 " + (p.compact ? "" : "flex-1")}>
              <Image src={FolderOpened} class="size-[18px] tint-memory-gold" />
              <View selectable class="flex-1 min-w-0" tooltip={<Tip text={project().project_path} />}>
                <Text class={regular + "font-medium text-memory-text"}>{project().name}</Text>
                <Text class={small} style={{numberOfLines: 1}}>{project().project_path}</Text>
              </View>
            </View>
            <View class={"flex-row items-center justify-between gap-3 " + (p.compact ? "ml-7" : "")}>
              <Text class={"text-xs " + (project().path_status === "available" ? "text-memory-subtle" : "text-memory-gold")}>
                {T(project().path_status === "available" ? "projectPathAvailable" :
                  project().path_status === "missing" ? "projectPathMissing" : "projectPathUnavailable")}
              </Text>
              <Action id={"relink-" + project().projectId} disabled={care.blocked} icon={FolderOpened}
                aria={project().name + " · " + T("projectChooseNewPath")}
                loading={care.busy && care.relinkOperation?.project.projectId === project().projectId}
                label={T(project().path_status === "available" ? "projectChangePath" : "projectChooseNewPath")}
                press={() => void care.relinkProject(project())} />
            </View>
          </View>
        }</Each>
      </View>
    </If>
    <If when={care.relinkOperation}><RelinkResult /></If>
    <If when={care.relinkOperation?.stage === "conflict"}><ProjectConflict /></If>
  </View>
}
