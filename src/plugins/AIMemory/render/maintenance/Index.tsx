import { Image, Scroll, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { Tip } from "../../../../components/UI"
import { MemoryMaintenance as care } from "./maintenance-manager"
import { MemoryT as T } from "../lang"
import FolderOpened from "../../../../../assets/icons/element-plus/FolderOpened.svg"
import { displayDate, recoverySummary } from "../presentation"
import { Action, Disclosure, heading, regular, small, StateIcon, Warnings } from "./Controls"
import { ProjectPaths } from "./ProjectPaths"
import Download from "../../../../../assets/icons/element-plus/Download.svg"
import Upload from "./icons/Upload.svg"
import DocumentChecked from "./icons/DocumentChecked.svg"
import RefreshRight from "./icons/RefreshRight.svg"

const report = () => care.inspection?.data
const healthTone = () => {
  const value = report()
  if (!value || care.inspection?.outcome !== 'success') return 'warning'
  return care.projectsResult?.outcome !== 'success' ||
    care.projectsResult.data?.some((project) => project.path_status !== 'available') ||
    value.warnings.length ||
    value.primary.status === 'invalid' ||
    value.previous.status === 'invalid' ||
    value.unmappedProjectIds.length
    ? 'warning'
    : 'healthy'
}
const healthLabel = () => {
  if (care.checking) return T('maintenanceChecking')
  const value = report()
  if (!value || care.inspection?.outcome !== 'success')
    return T(care.inspection?.error_code ?? 'maintenance_check_failed')
  if (value.warnings.length) return T('maintenanceCheckIncomplete')
  if (value.primary.status === 'invalid') return T('maintenanceLinksDamaged')
  if (value.unmappedProjectIds.length) return T('maintenanceLinksUnlinked')
  if (care.projectsResult?.outcome !== 'success')
    return T(care.projectsResult?.error_code || 'project_list_unavailable')
  if (care.projectsResult.data?.some((project) => project.path_status !== 'available'))
    return T('projectPathsNeedRelink')
  if (value.previous.status === 'invalid') return T('maintenancePreviousDamaged')
  return T('maintenanceLinksHealthy')
}
const mappingLabel = (status: string) => T(status === 'missing' ? 'maintenanceNoMapping' : status)
const operationLabel = () => {
  const operation = care.operation
  if (!operation) return ''
  if (operation.stage !== 'complete')
    return T(
      operation.stage === 'selecting'
        ? 'maintenanceSelecting'
        : operation.stage === 'confirming'
          ? 'maintenanceConfirming'
          : operation.kind === 'backup'
            ? 'maintenanceBackingUp'
            : 'maintenanceRestoring'
    )
  return T(
    operation.result?.outcome === 'success'
      ? operation.kind === 'backup'
        ? 'maintenanceBackupDone'
        : 'maintenanceRestoreDone'
      : (operation.result?.error_code ?? 'maintenance_failed')
  )
}

function Card(p: { backup: boolean; compact: boolean }) {
  const kind = p.backup ? "backup" : "restore"
  const path = () => (p.backup ? care.lastBackup?.path : care.lastRestore?.safetyBackupPath) || ""
  return <View class={"min-w-0 items-start border rounded-xl " +
    (p.compact ? "p-[18px] gap-3.5 " : "flex-1 p-[22px] gap-[18px] ") +
    (p.backup ? "bg-memory-backup border-memory-stroke/25" : "bg-memory-panel border-memory-stroke/15")}>
    <View class={"size-[42px] items-center justify-center rounded-[11px] border " +
      (p.backup ? "bg-memory-gold/8 border-memory-stroke/20" : "bg-memory-soft/2 border-memory-soft/7")}>
      <Image src={p.backup ? Download : Upload} class={"size-[22px] " + (p.backup ? "tint-memory-gold" : "tint-memory-subtle")} />
    </View>
    <View class="w-full">
      <Text class={heading}>{T(p.backup ? "maintenanceBackup" : "maintenanceRestore")}</Text>
      <Text class={regular + "mt-[5px] text-memory-muted"}>{T(p.backup ? "maintenanceBackupHelp" : "maintenanceRestoreHelp")}</Text>
    </View>
    <View class="mt-auto">
      <Action id={kind} label={T(p.backup ? "maintenanceBackupAction" : "maintenanceRestoreAction")} large primary={p.backup}
        icon={p.backup ? Download : Upload} loading={care.busy && care.operation?.kind === kind}
        disabled={care.blocked} press={() => void (p.backup ? care.backup() : care.restore())} />
    </View>
    <If when={path()}>
      <View class="w-full pt-3.5 border-t border-memory-stroke/10">
        <Text class={small}>{p.backup ? T("maintenanceLastBackup") + " · " + displayDate(care.lastBackup?.createdAt) : T("maintenanceSafetyBackup")}</Text>
        <Button testID={"memory-" + kind + "-folder"} tooltip={<Tip text={path()} />}
          class="mt-1 flex-row items-center gap-2 focus-visible:outline" disabled={care.opening[path()]} onPress={() => void care.openDirectory(path())}>
          <Image src={FolderOpened} class="size-[18px] tint-memory-gold" />
          <Text class="flex-1 text-xs text-memory-gold" style={{numberOfLines:1}}>{path()}</Text>
        </Button>
      </View>
    </If>
  </View>
}

function Operation() {
  const result = () => care.operation?.result
  const warning = () => !!result() && result()?.outcome !== "success"
  return <View class={"mt-4 flex-row items-center gap-3 px-4 py-[13px] border rounded-[9px] " +
    (warning() ? "border-memory-gold/25 bg-memory-gold/3" : "border-memory-healthy/25 bg-memory-healthy/4")}>
    <StateIcon busy={care.busy} healthy={!warning()} />
    <View class="flex-1 min-w-0">
      <Text class={regular + "font-medium " + (warning() ? "text-memory-gold" : "text-memory-healthy")}>{operationLabel()}</Text>
      <If when={result()?.outcome === "unknown"}>
        <Text class={small + " mt-[5px]"}>{T("maintenanceUnknownHelp")}</Text>
      </If>
      <If when={warning() && result()?.data?.safetyBackupPath}>
        <Button testID="memory-safety" class="self-start focus-visible:outline"
          onPress={() => void care.openDirectory(result()?.data?.safetyBackupPath)}>
          <Text class="text-xs text-memory-gold">{T("maintenanceOpenSafetyBackup")}</Text>
        </Button>
      </If>
      <Warnings id="operation-warnings" warnings={result()?.data?.warnings ?? []} />
    </View>
    <If when={result()?.outcome === "unknown"}>
      <Action id="status" label={T("maintenanceCheckResult")} press={() => void care.checkOperation()} />
    </If>
  </View>
}

function Stat(p: { compact: boolean; name: string; value: string }) {
  return <View class={"flex-row flex-wrap gap-x-4 gap-y-[5px] " + (p.compact ? "justify-between" : "flex-1")}>
    <Text class={small}>{T(p.name)}</Text>
    <Text class="text-xs font-medium text-memory-text">{p.value}</Text>
  </View>
}

function Report(p: { compact: boolean }) {
  const open = signal(false)
  const errors = () => [
    ...(report()?.warnings.map(w => w.code) ?? []), report()?.primary.error_code, report()?.previous.error_code,
    report()?.unmappedProjectIds.length ? "maintenanceUnlinkedHelp" : undefined
  ].flatMap(key => key ? [T(key)] : [])
  return <View class="mt-4">
    <Disclosure id="details" open={open()} toggle={() => open.set(!open())} />
    <If when={open() && report()}>
      <View class={"border-t border-memory-stroke/10 mt-[18px] pt-4 " + (p.compact ? "gap-2.5" : "flex-row gap-4")}>
        <Stat name="maintenanceCurrentLinks" compact={p.compact} value={mappingLabel(report()!.primary.status)} />
        <Stat name="maintenancePreviousLinks" compact={p.compact} value={mappingLabel(report()!.previous.status)} />
        <Stat name="maintenanceUnlinked" compact={p.compact} value={String(recoverySummary(report()!).unmappedCount ?? T("notChecked"))} />
      </View>
      <If when={errors().length > 0}><Text class={small + " mt-[5px]"}>{errors().join("\n")}</Text></If>
      <Each of={report()?.unmappedProjectIds ?? []} key={id => id}>{id =>
        <Text class={small + " font-mono"}>{id()}</Text>
      }</Each>
    </If>
  </View>
}

export function Maintenance() {
  const width = signal(880)
  const compact = () => width() <= 680
  const root = () => care.runtimeResult?.data?.dataRoot ?? ""
  void care.refresh(true)
  return <View testID="memory-maintenance" onLayout={e => width.set(e.bounds.size.width)}
    class="flex-1 min-h-0 min-w-0 w-full rounded-xl overflow-hidden border border-memory-stroke/15 bg-memory-bg">
    <Scroll class="flex-1 min-h-0">
      <View class="p-5">
        <View class="flex-row items-center justify-between gap-5 mb-5">
          <View class="flex-1 min-w-0">
            <Text class="text-[11px] font-mono text-memory-hint" style={{letterSpacing:1.76}}>MEMORY CARE</Text>
            <Text class="text-[26px] leading-[36.4px] font-medium my-2 text-memory-heading">{T("maintenance")}</Text>
            <Text class={regular + "text-memory-muted"}>{T("maintenanceIntro")}</Text>
          </View>
          <View class="flex-row items-center gap-2 shrink-0">
            <View class="size-1.5 rounded-full bg-memory-subtle" />
            <Text class="text-xs text-memory-subtle">{T("maintenanceLocal")}</Text>
          </View>
        </View>
        <View class={"gap-4 " + (compact() ? "" : "flex-row")}>
          <Card backup compact={compact()} />
          <Card backup={false} compact={compact()} />
        </View>
        <If when={care.operation}><Operation /></If>
        <View class={"mt-5 bg-memory-panel rounded-xl border border-memory-stroke/15 " +
          (compact() ? "p-[18px]" : "py-5 px-[22px]")}>
          <View class="flex-row items-center gap-3">
            <Image src={DocumentChecked} class="size-5 tint-memory-hint" />
            <View class="flex-1 min-w-0">
              <Text class={heading}>{T("maintenanceProjectLinks")}</Text>
              <Text class={small + " mt-[5px]"}>{T("maintenanceProjectLinksHelp")}</Text>
            </View>
            <Action id="check" icon={RefreshRight} rotating={care.checking} label={T("maintenanceCheckAction")}
              disabled={care.checking || care.busy} press={() => void care.refresh(true)} />
          </View>
          <View class="flex-row items-center gap-[9px] mt-[22px]">
            <StateIcon busy={care.checking} healthy={healthTone() === "healthy"} />
            <Text class={regular + "flex-1 font-medium " + (healthTone() === "healthy" ? "text-memory-healthy" : "text-memory-gold")}>{healthLabel()}</Text>
          </View>
          <ProjectPaths compact={compact()} />
          <If when={report()}><Report compact={compact()} /></If>
        </View>
        <View class="flex-row items-center gap-3 pt-5 px-1 pb-1">
          <Image src={FolderOpened} class="size-5 tint-memory-hint" />
          <View class="flex-1 min-w-0" selectable>
            <Text class={regular + "font-medium text-memory-text"}>{T("dataDirectory")}</Text>
            <Text class={small + " mt-[5px]"}>{root() || T(care.runtimeResult?.error_code || "maintenanceLoading")}</Text>
          </View>
          <Action id="open-data" label={T("openFolder")} icon={FolderOpened}
            disabled={!root() || care.opening[root()]} press={() => void care.openDirectory(root())} />
        </View>
        <If when={care.directoryError}>
          <Text class={regular + "text-memory-danger mt-[5px]"}>{T(care.directoryError!)}</Text>
        </If>
      </View>
    </Scroll>
  </View>
}
