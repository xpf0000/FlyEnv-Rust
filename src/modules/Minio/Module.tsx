import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { CatalogOperations } from "../../components/VersionManager/CatalogOperations"
import VersionManager from "../../components/VersionManager/Index"
import { managedArchiveSource } from "../../components/VersionManager/ManagedArchiveSource"
import { PackageSources } from "../../components/VersionManager/PackageSources"
import { versionTabs } from "../../components/VersionManager/Navigation"
import { Common } from "./Common"
import { cleanup, platform, effect, openUrl, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import ModulePage from "../../components/ModulePage/Index"
import { serviceInstallationTable } from "../../components/ServiceManager/Installations"
import ServiceManager from "../../components/ServiceManager/Index"
import { Action, button, confirm, Empty, Field, IconButton, Segments, Tip } from "../../components/UI"
import { lazyService } from "../../core/Module/LazyService"
import { DocumentController } from "../../core/Module/DocumentController"
import { serviceTargets } from "../../core/Module/StartupTargets"
import { fail, messageError, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Installation } from "../../bridge"
import type { Operations, Storage } from "./Wire"

registerMessages("minio", {
  exited: ["MinIO stopped unexpectedly", "MinIO 意外退出"],
  cleanup: ["MinIO was removed. Some files remain.", "已移除 MinIO，仍有部分文件需要清理。"],
  web: ["Open MinIO Console", "打开 MinIO 控制台"],
  copyUsername: ["Copy username", "复制用户名"],
  copyPassword: ["Copy password", "复制密码"],
  folder: ["Data Directory:", "数据目录："],
  openFolder: ["Open object data directory", "打开对象存储目录"],
  change: ["Change directory", "更改目录"],
  choose: ["Choose folder", "选择文件夹"],
  adopt: ["Use this directory with the selected MinIO release? Starting MinIO may update its objects and metadata. Back up existing data first.", "确认将此目录用于所选 MinIO 版本？启动可能更新已有对象和元数据，请先备份。"],
  apply: ["Apply directory", "应用目录"],
  private: ["Private volumes", "私有存储目录"],
  folderName: ["Directory name or private path", "目录名或私有路径"],
  stdout: ["Standard output", "标准输出"],
  stderr: ["Standard error", "标准错误"],
  log: ["Log", "日志"],
  changed: ["Reload the MinIO log before clearing it.", "请重新加载 MinIO 日志后再清空。"],
  credentials: [
    "Import keeps local root credentials. Replace <stored-credential> and save to change them.",
    "导入保留本机根凭证。更换时请替换 <stored-credential> 并保存。",
  ],
})
type Client = ModuleClient<Installation, Operations>
const mask = (text: string) =>
  text.replace(
    /^([^\S\r\n]*#?[^\S\r\n]*MINIO_ROOT_(?:USER|PASSWORD)[^\S\r\n]*=)[^\r\n]*/gm,
    "$1<stored-credential>",
  )

function Selected(p: { client: Client; bin: string; logs?: boolean }) {
  const target = signal<Storage | null>(null),
    error = signal(""),
    edit = signal(false),
    draft = signal(""),
    pending = signal(false)
  const stream = signal("error")
  let alive = true
  cleanup(() => {
    alive = false
  })
  const load = async () => {
    error.set("")
    try {
      const item = await p.client.specific("storage", { bin: p.bin })
      if (alive) target.set(item)
    } catch (e) {
      if (alive) error.set(String(e))
    }
  }
  void load()
  const change = async (path: string) => {
    if (pending() || !path.trim()) return
    pending.set(true)
    try {
      if (path.startsWith("/") && !path.startsWith(target()?.root + "/") &&
          (!await confirm(t("minio.apply"), path + "\n" + t("minio.adopt")) || !alive)) return
      const item = await p.client.specific("setStorage", { bin: p.bin, path })
      if (alive) {
        target.set(item)
        edit.set(false)
        error.set("")
      }
    } catch (e) {
      if (alive) error.set(String(e))
    } finally {
      if (alive) pending.set(false)
    }
  }
  const pick = async () => {
    try {
      const dir = await FlyEnv.chooseServiceDataDirectory("minio", p.bin)
      if (!dir) return
      try {
        if (alive) await change(dir)
      } finally {
        await p.client.specific("cancelStorage", {bin: p.bin, path: dir})
      }
    } catch (e) {
      if (alive) error.set(String(e))
    }
  }
  return (
    <If
      when={!!target()}
      else={
        <Empty
          label={error() || t("loading")}
          action={
            <View class="flex-row gap-2">
              <Action label={t("retry")} onPress={() => void load()} />
              <If when={!p.logs && !!error()}>
                <Action label={t("minio.choose")} disabled={pending()} onPress={() => void pick()} />
              </If>
            </View>
          }
        />
      }
    >
      <If
        when={!p.logs}
        else={
          <View class="flex-1">
            <Segments
              id="minio-log-stream"
              value={stream()}
              onChange={stream.set}
              items={[
                { value: "error", title: t("minio.stderr") },
                { value: "out", title: t("minio.stdout") },
              ]}
            />
            <Each
              of={target() ? [stream() === "out" ? target()!.stdoutKind : target()!.stderrKind] : []}
              key={(kind) => kind}
            >
              {(kind) => (
                <LogView
                  editorId="minio-log"
                  label="MinIO"
                  read={(cursor) => p.client.readLog(kind(), cursor)}
                  reveal={() => p.client.revealLog(kind())}
                  clear={(cursor) => {
                    if (!cursor) throw new Error(t("minio.changed"))
                    return p.client.clearLog(kind(), cursor.id)
                  }}
                  fail={fail}
                />
              )}
            </Each>
          </View>
        }
      >
        <View class="min-w-0 flex-1 gap-1 px-2">
          <View class="flex-row items-center gap-2">
            <Text class="shrink-0 text-sm text-foreground">{t("minio.folder")}</Text>
            <Button
              testID="minio-directory"
              accessibilityLabel={`${t("minio.openFolder")} · ${target()?.path ?? ""}`}
              tooltip={<Tip text={target()?.path ?? ""} />}
              class={button + " min-w-0 shrink h-8"}
              onPress={() => void FlyEnv.openServiceDataDirectory("minio", p.bin).catch(fail)}
            >
              <Text class="text-sm text-foreground" style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}>
                {target()?.path ?? ""}
              </Text>
            </Button>
            <IconButton
              id="minio-change-directory"
              name="edit"
              label={t("minio.change")}
              onPress={() => {
                draft.set(target()?.path ?? "")
                edit.set(!edit())
              }}
            />
          </View>
          <If when={edit()}>
            <Text class="text-xs text-muted-foreground">
              {t("minio.private")} · {target()?.root}
            </Text>
            <View class="flex-row items-center gap-2">
              <Field
                id="minio-folder"
                placeholder={t("minio.folderName")}
                value={draft()}
                onChange={draft.set}
                disabled={pending()}
              />
              <Action
                id="minio-choose"
                label={t("minio.choose")}
                disabled={pending()}
                onPress={() => void pick()}
              />
              <Action
                id="minio-apply"
                label={t("minio.apply")}
                disabled={pending() || !draft().trim()}
                onPress={() => void change(draft())}
              />
            </View>
          </If>
          <If when={!!error()}>
            <Text class="text-xs text-destructive">{error()}</Text>
          </If>
        </View>
      </If>
    </If>
  )
}

export function createMinioModule(sessions: TerminalSessions) {
  return lazyService(
    {
      typeFlag: "minio",
      moduleType: "objectStorage",
      label: { en: "MinIO", zh: "MinIO" },
      icon: "minio",
      asideIcon: { size: 30, contain: true },
      asideIndex: 4,
      isService: true,
      isTray: true,
      platforms: ["macOS", "Linux"],
      capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog"],
    },
    (current) => {
      const client = new ModuleClient<Installation, Operations>("minio")
      const table = serviceInstallationTable("minio", "MinIO", client, current, {
        catalogSelection: true,
        selectFirst: true, bindRowStop: true, onError: messageError,
        switchVersion: (bin, interactive) => client.control("start", bin, interactive),
      })
      const { list, provider } = table
      provider.keepColumns = true
      // A failed command is already reported by the table. Several monitors can
      // await the same poll, so report an unexpected exit once per running PID.
      const exited = signal<number | null>(null)
      const refresh = list.refreshStatus
      list.refreshStatus = async () => {
        const before = list.service()
        if (!await refresh() || !current()) return false
        const after = list.service()
        if (before?.state === "running" && after?.state === "error" && after.error &&
            before.generation === after.generation && exited() !== after.generation && !list.serviceBusy()) {
          exited.set(after.generation)
          messageError(after.error, "minio.exited")
        }
        return true
      }
      if (provider.service) {
        const status = provider.service.status
        provider.service.status = () => {
          const row = status()
          return row?.state === "error" && list.service()?.generation === exited() ? { ...row, error: null } : row
        }
      }
      const navigation = versionTabs(true)
      const { source, removal } = managedArchiveSource("minio", "MinIO", client, table, { current })
      const Removal = removal.view
      const catalogs = new PackageSources(platform.os, platform.os === "macos", client, ["brew"])
      const operations = new CatalogOperations(sessions, catalogs, {
        module: "minio", label: "MinIO", inlineBrew: true, installed: list.refreshAfterChange,
      })
      const versions = {
        catalogs, operations, static: platform.os === "macos" ? source : undefined,
        homepage: { label: "MinIO", url: "https://github.com/minio/minio" },
      }
      const web = signal<string | null>(null),
        copying = signal(false)
      const document = new DocumentController({
        read: client.readConfig,
        save: list.saveWithRestart(client.saveConfig),
        fail,
        discard: () => confirm(t("reload"), t("discard")),
        saved: (f) => notify("saved", f.path),
      })
      const tools = {
        ...client.configTools,
        importFile: async () => {
          const raw = await client.configTools.importFile()
          if (raw === null) return null
          const imported = mask(raw)
          if (current() && raw !== imported) notify("minio.credentials")
          return imported
        },
        exportFile: (name: string, text: string) => client.configTools.exportFile(name, mask(text)),
      }
      const openConsole = async () => {
        try {
          const before = list.service()
          if (!current() || before?.state !== "running" || list.serviceBusy()) return
          const url = await client.specific("consoleUrl", {})
          if (!url || !current() || !await list.refreshStatus()) return
          const after = list.service()
          if (current() && after?.state === "running" && !list.serviceBusy() &&
              before.generation === after.generation && before.pid === after.pid) await openUrl(url)
        } catch (e) {
          if (current()) fail(e)
        }
      }
      const copyConsoleCredential = async (secret: boolean) => {
        const running = list.service()
        if (!web() || running?.state !== "running" || copying() || list.serviceBusy()) return
        copying.set(true)
        try {
          await FlyEnv.copyMinioConsoleCredential(String(running.generation), secret)
          if (current()) notify("copied")
        } catch (e) {
          if (current()) fail(e)
        } finally {
          copying.set(false)
        }
      }
      const selected = (logs = false) => (
        <If when={!!list.current()} else={logs ? <Empty label={t("notSelected")} /> : undefined}>
          <Each of={list.current() ? [list.current()!] : []} key={(item) => item.bin}>
            {(item) => <Selected client={client} bin={item().bin} logs={logs} />}
          </Each>
        </If>
      )
      // A startup group can start MinIO while this tab is unmounted.
      // Resolve the active generation afresh when the toolbar returns.
      function ServiceTools() {
        web.set(null)
        cleanup(() => { generation++ })
        let observed = ""
        let generation = 0
        effect(() => {
          const s = list.service()
          const identity = s?.state === "running" ? s.bin + "@" + s.generation : ""
          if (identity === observed) return
          observed = identity
          const token = ++generation
          web.set(null)
          if (identity)
            void client
              .specific("consoleUrl", {})
              .then((url) => {
                if (current() && token === generation) web.set(url)
              })
              .catch((e) => {
                if (current() && token === generation) fail(e)
              })
        })
        return (
          <View class="flex-1 min-w-0 flex-row items-center">
            <If when={!!web()}>
              <IconButton
                success size={20} id="minio-console"
                name="http"
                label={t("minio.web")}
                onPress={() => void openConsole()}
              />
            </If>
            {selected()}
            <If when={!!web()}>
              <IconButton
                name="Document" id="minio-copy-username"
                label={t("minio.copyUsername")}
                disabled={copying() || list.serviceBusy()}
                onPress={() => void copyConsoleCredential(false)}
              />
              <IconButton
                name="lock" id="minio-copy-password"
                label={t("minio.copyPassword")}
                disabled={copying() || list.serviceBusy()}
                onPress={() => void copyConsoleCredential(true)}
              />
            </If>
          </View>
        )
      }
      const tabs = [
        {
          id: "service",
          title: () => t("service"),
          page: () => (
            <View class="flex-1">
              <ServiceManager
                provider={provider} onNavigate={navigation.choose} showServiceStatus={false}
                tools={() => <ServiceTools />}
              />
            </View>
          ),
        },
        { id: "versions", title: () => t("versions"), page: () =>
          <><VersionManager provider={versions} /><Removal /></> },
        {
          id: "config",
          title: () => t("config"),
          page: () => (
            <>
              <Configuration
                editorId="minio-config-editor"
                language="conf"
                document={document}
                tools={tools}
                userFile={{reloadNeeded: () => false}}
                documentation="https://github.com/minio/minio/blob/master/docs/config/README.md"
                common={setValid => <Common document={document} setValid={setValid} />}
                check={{
                  disabled: () => !list.selected() || list.serviceBusy(),
                  run: () => void list.serviceAction("check"),
                }}
              />
            </>
          ),
        },
        { id: "logs", title: () => t("minio.log"), page: () => selected(true) },
      ]
      const scan = async () => {
        const ok = await list.scan(false)
        if (ok && current()) navigation.scanned(list.selected())
        return ok
      }
      return {
        page: () => <ModulePage id="minio-tabs" tabs={tabs} selected={navigation.tab()} onChange={navigation.choose} />,
        service: {
          fetching: list.serviceBusy,
          running: list.running,
          disabled: () => list.serviceBusy() || !list.service() || (!list.running() && !list.selected()),
          disabledReason: () =>
            list.serviceBusy() ? "busy" : !list.selected() ? "notSelected" : "serviceStatusUnavailable",
          toggle: list.toggleService,
        },
        groupControl: list.groupControl,
        startupTargets: serviceTargets(list, scan),
        initialize: async () => (await Promise.all([scan(), list.refreshStatus()])).every(Boolean),
        monitor: list.serviceInUse,
        tick: () => {
          void list.refreshStatus()
        },
        inUse: () => list.serviceInUse() || document.saving() || operations.pending() ||
          sessions.owns("minio") || source.busy() || source.active(),
        dirty: document.dirty,
        refreshInstalled: () => {
          void list.refreshAfterChange()
        },
        dispose: () => {
          operations.dispose()
          catalogs.dispose()
          removal.close()
          source.dispose()
          list.invalidate()
        },
      }
    },
  )
}
