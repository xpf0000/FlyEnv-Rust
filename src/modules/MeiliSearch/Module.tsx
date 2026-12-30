import { cleanup, Image, openUrl, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import type { TerminalSessions } from "../../components/Terminal/Sessions"
import { Action, button, confirm, Empty, Glyph, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { managedServicePages } from "../../components/VersionManager/ManagedService"
import { DocumentController } from "../../core/Module/DocumentController"
import { lazyService } from "../../core/Module/LazyService"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { Common, commonDraft } from "./Common"
import type { DocumentTarget, Operations } from "./Wire"

registerMessages("meilisearch", {
  openWeb: ["Open Meilisearch", "打开 Meilisearch"],
  directory: ["Working Directory", "工作目录"],
  choose: ["Choose working directory", "选择工作目录"],
  select: ["Please select a version first", "请先选择版本"],
  cleanup: ["Meilisearch was removed. Some files remain.", "已移除 Meilisearch，仍有部分文件需要清理。"],
})

type Client = ModuleClient<Installation, Operations>

export function createMeilisearchModule(sessions: TerminalSessions) {
  return lazyService({
    loadingReason: "sidebarSwitch.loading",
    sidebarColors: true,
    typeFlag: "meilisearch", moduleType: "searchEngine", label: { en: "Meilisearch", zh: "Meilisearch" },
    icon: "meilisearch", asideIcon: { size: 18, contain: true, expandedEndPadding: 10 }, asideIndex: 13,
    isService: true, isTray: true, platforms: ["macOS", "Linux"],
    capabilities: ["installations", "service", "check", "config", "logs", "versions", "packageCatalog", "terminal"],
  }, current => {
    const client = new ModuleClient<Installation, Operations>("meilisearch")
    const pages = managedServicePages(client, current, {
      module: "meilisearch", unrecognizedCandidate: true, label: "Meilisearch", releaseLabel: "MeiliSearch",
      homepage: "https://github.com/meilisearch/meilisearch/releases", brew: { sessions },
    })
    const { list, lifecycle } = pages
    const running = () => !list.changingService() && list.running() &&
      list.installations().some(item => item.bin === list.service()?.bin)
    const openWeb = async () => {
      const before = list.service()
      if (!before?.pid || !running() || list.serviceBusy()) return
      try {
        const url = await client.specific("webUrl", {})
        if (!url || !current() || !(await list.refreshStatus())) return
        const after = list.service()
        if (current() && running() && before.pid === after?.pid && before.generation === after.generation)
          await openUrl(url)
      } catch (error) { if (current()) fail(error) }
    }
    const selected = () => list.current()?.bin ?? ""
    const Tools = () => <>
      <If when={running()}>
        <Button testID="meilisearch-open-web" class={button + " ml-1 h-[26px] w-9"}
          accessibilityLabel={t("meilisearch.openWeb")} onPress={() => void openWeb()}>
          <Image src={icon("http")} class="ml-[10px] size-5 tint-[#01cc74]" />
        </Button>
      </If>
      <Each of={[selected()]} key={bin => bin}>
        {bin => <SelectedDocument client={client} bin={bin()} directory />}
      </Each>
    </>
    let draft: DocumentController | undefined
    const tools = configDialogTools(client, "conf")
    function Config() {
      list.beginConfigEditor()
      if (!draft || (!draft.dirty() && !draft.saving() && !draft.loading())) {
        draft = new DocumentController({
          read: client.readConfig, missingMessage: missingConfigMessage,
          save: list.saveWithRestart(client.saveConfig), fail,
          discard: () => confirm(t("reload"), t("discard")), saved: () => messageSuccess("success"),
        })
      }
      const document = draft
      const fields = commonDraft(document)
      return <Configuration onError={fail} searchRefresh={false} monacoLayout onExported={() => messageSuccess("success")}
        editorId="meilisearch-config-editor" language="ini" fileCard
        document={document} tools={tools} flushCommon={fields.flush}
        common={setValid => <Common document={fields} setValid={setValid} />}
        documentation="https://meilisearch.axllent.org/docs/configuration/runtime-options/" />
    }
    const tabs = [
      pages.serviceTab(Tools), pages.versionTab,
      { id: "config", title: () => t("config"), page: Config },
      { id: "logs", title: () => t("managedService.log"), page: () =>
        <Each of={[selected()]} key={bin => bin}>
          {bin => <SelectedDocument client={client} bin={bin()} />}
        </Each> },
    ]
    return {
      ...lifecycle,
      page: pages.page(tabs),
      inUse: () => lifecycle.inUse() || !!draft?.saving(),
      dirty: () => !!draft?.dirty(),
    }
  })
}

function SelectedDocument(p: { client: Client; bin: string; directory?: boolean }) {
  const target = signal<DocumentTarget | null>(null)
  const error = signal("")
  let open = true
  cleanup(() => { open = false })
  const load = async () => {
    error.set("")
    try {
      const value = await p.client.specific("documentTarget", { bin: p.bin })
      if (open) target.set(value)
    } catch (cause) {
      if (open) error.set(String(cause))
    }
  }
  if (p.bin) void load()
  if (p.directory) {
    const choosing = signal(false)
    const choose = async () => {
      if (choosing()) return
      choosing.set(true)
      try {
        if (!p.bin) {
          // Index.vue still opens the picker here. There is no installation
          // to bind the chosen directory to until a version is selected.
          await FlyEnv.chooseConfigDirectory("", true)
          return
        }
        const dir = await FlyEnv.chooseServiceDataDirectory("meilisearch", p.bin, true)
        if (open && dir) await load()
      } catch (cause) {
        if (open) fail(cause)
      } finally {
        if (open) choosing.set(false)
      }
    }
    const path = () => !p.bin ? t("meilisearch.select") : error() || target()?.directory || t("loading")
    // Header already supplies 8 of the 16 pt before the directory label.
    return <View class="flex-row min-w-0 shrink items-center gap-1 pl-2 pr-2">
      <Text class="shrink-0 text-sm text-helper-heading">{t("meilisearch.directory") + ":"}</Text>
      <Button testID="meilisearch-directory" class="group min-w-0 shrink h-[30px] justify-center items-start focus-visible:ring-2 focus-visible:ring-ring"
        accessibilityLabel={path()} tooltip={<Tip text={path()} />} disabled={!target()}
        onPress={() => void FlyEnv.openServiceDataDirectory("meilisearch", p.bin).catch(fail)}>
        <Text class="min-w-0 shrink text-sm text-helper-heading group-hover:text-yellow-500"
          style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{path()}</Text>
      </Button>
      <Button testID="meilisearch-choose" class={button + " size-5 shrink-0"}
        accessibilityLabel={t("meilisearch.choose")} disabled={choosing()} onPress={() => void choose()}>
        <Glyph size={14} name="Edit" />
      </Button>
      <If when={!!error()}><Action label={t("retry")} onPress={() => void load()} /></If>
    </View>
  }
  return <If when={!p.bin || !!target()} else={<Empty label={error() || t("loading")} action={
    <If when={!!error()}><Action label={t("retry")} onPress={() => void load()} /></If>} />}>
    <LogView presentation="file" monacoLayout revealHint={logOpenHint} editorId="meilisearch-log" label={t("managedService.log")} fileCard missingFile={!p.bin}
      read={cursor => p.client.readLog(target()!.stderrKind, cursor)}
      reveal={() => p.client.revealLog(target()!.stderrKind)}
      clear={cursor => p.client.clearConfirmedLog(target()!.stderrKind, cursor)} fail={fail} />
  </If>
}
