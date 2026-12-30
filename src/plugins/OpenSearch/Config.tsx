// FlyEnv c39c72d plugins/opensearch/render/{Config,Logs}.vue and components/Conf/index.vue.
import { cleanup, Image, reduceMotion, Scroll, signal, Text, View } from "nsh"
import { AlertDialog, Button, Input } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import type { Installation } from "../../bridge"
import { configDialogTools, logOpenHint, missingConfigMessage } from "../../components/Conf/FileTools"
import { Configuration } from "../../components/Conf"
import { LogView } from "../../components/Log"
import { CardAppearance, RaisedCard } from "../../components/UI/ModuleCard"
import { Action, confirm, Empty, Segments, Toggle } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { DocumentController } from "../../core/Module/DocumentController"
import { messageError as fail, messageSuccess } from "../../core/Notification"
import { t } from "../../lang"
import { tr } from "./lang"
import { createSettings, type Client, type Runtime } from "./Settings"
import type { Target } from "./Wire"

const names = ["opensearch.yml", "jvm.options", "log4j2.properties"]
const heading = "text-sm h-[24.5px] leading-[24.5px] text-helper-heading"
const description = "text-xs leading-4 text-helper-heading opacity-60"
const tlsButton = "group self-start flex-row gap-1.5 h-8 items-center justify-center rounded px-[15px] " +
  "border border-form-border bg-card hover:border-helper-button-edge hover:bg-helper-button-hover " +
  "disabled:border-helper-popover-border disabled:bg-card focus-visible:ring-2 focus-visible:ring-ring"
const tlsText = "text-sm font-medium text-dialog-foreground group-hover:text-primary"
type Settings = ReturnType<typeof createSettings>
type Binding = ReturnType<Settings["bind"]>

async function confirmRestart() {
  const response = await AlertDialog.show({
    title: tr("devMode"), description: tr("devModeRestartTip"),
    actions: [
      { id: "cancel", role: "cancel", label: t("cancel") },
      { id: "restart", role: "default", label: tr("devModeRestartNow") },
    ],
  })
  return response.action === "restart"
}

function CAInput(p: { field: "caCert" | "caKey"; settings: Settings }) {
  const path = p.settings[p.field]
  const cert = p.field === "caCert"
  const label = () => tr(cert ? "tlsCACert" : "tlsCAKey")
  let active = true
  cleanup(() => { active = false })
  async function chooseCA() {
    try {
      const selected = await FlyEnv.chooseConfigPath("")
      if (active && selected) path.set(selected)
    } catch (error) { if (active) fail(error) }
  }
  return <View class="flex-row h-8 items-center">
    <View class="h-8 min-w-[91px] pl-[19px] pr-5 justify-center rounded-l border border-r-0 border-form-border bg-dropdown-focus">
      <Text class="text-sm text-message-info">{label()}</Text>
    </View>
    <Input testID={"opensearch-" + p.field} accessibilityLabel={label()} value={path()}
      autoCorrect={false} autoCapitalize="none" placeholder={label()} onChange={e => path.set(e.value)}
      class="flex-1 min-w-0 h-8 px-2.5 text-sm text-dialog-foreground bg-card placeholder:text-message-close border border-form-border hover:border-form-border-hover focus:border-primary" />
    <Button testID={"opensearch-choose-" + p.field} accessibilityLabel={label()} onPress={() => void chooseCA()}
      class="w-11 h-8 justify-center items-center rounded-r border border-l-0 border-form-border bg-dropdown-focus">
      <Text class="text-sm font-medium text-message-info">…</Text>
    </Button>
  </View>
}

function Common(p: { settings: Settings; binding: Binding }) {
  const { settings, binding } = p
  return <View class="min-h-0 flex-1 p-6">
    <Scroll testID="opensearch-common" class="min-h-0 flex-1">
      <View class="flex-row items-center gap-3 p-2">
        <Toggle id="opensearch-dev-mode" label={tr("devMode")} elementPlus preference checked={binding.dev()}
          disabled={binding.blocked()} onChange={() => void binding.apply(!binding.dev())} />
        <View class="flex-1 min-w-0">
          <Text class={heading}>{tr("devMode")}</Text>
          <Text class={description}>{tr("devModeDesc")}</Text>
        </View>
      </View>
      <View class="gap-3 p-2">
        <Text class={heading}>{tr("tlsTitle")}</Text>
        <Text class={description}>{tr("tlsDescription")}</Text>
        <CAInput settings={settings} field="caCert" />
        <CAInput settings={settings} field="caKey" />
        <Button class={tlsButton + " min-w-[133px]"}
          testID="opensearch-tls" accessibilityLabel={tr("tlsConfigure")} disabled={binding.tlsDisabled()}
          onPress={() => void binding.configure()}>
          <If when={settings.tlsApplying()}>
            <Image src={icon("Loading")} class={"size-3.5 tint-dialog-foreground" + (reduceMotion() ? "" : " animate-spin")} />
          </If>
          <Text class={binding.tlsDisabled() && !settings.tlsApplying()
            ? "text-sm font-medium text-disabled dark:text-white/50" : tlsText}>{tr("tlsConfigure")}</Text>
        </Button>
        <Text class={description}>{tr("tlsStopFirst")}</Text>
        <If when={!!binding.tlsResult()}>
          <View class="gap-2">
            <Text class="text-xs leading-4 text-helper-heading select-text">{tr("tlsInitialization")}</Text>
            <Text class="text-xs leading-4 text-helper-heading select-text">{tr("tlsBackup") + ": " + binding.tlsResult()?.backup}</Text>
            <Button class={tlsButton + " min-w-[118px]"}
              testID="opensearch-tls-directory" accessibilityLabel={tr("tlsOpenDirectory")} onPress={() => void binding.openDirectory()}>
              <Text class={tlsText}>{tr("tlsOpenDirectory")}</Text>
            </Button>
          </View>
        </If>
      </View>
    </Scroll>
  </View>
}

export function createDocuments(client: Client, list: Runtime, save: Client["saveConfig"]) {
  const settings = createSettings(client, list, confirmRestart)
  const documents = signal(new Map<string, DocumentController>())
  function Editor(p: { row: Installation; target: Target; name: string }) {
    list.beginConfigEditor()
    const { row, target, name } = p
    const kind = target.id + ":" + name
    const index = names.indexOf(name)
    let document = documents().get(kind)
    if (!document) {
      document = new DocumentController({
        read: () => client.readConfig(kind),
        missingMessage: missingConfigMessage,
        save: (text, revision) => list.current()?.bin === row.bin ? save(text, revision) : client.saveConfig(text, revision),
        discard: () => confirm(t("reload"), t("discard")),
        saved: () => messageSuccess("success"),
        fail,
      })
      documents.set(new Map([...documents()].filter(([, item]) =>
        item.dirty() || item.saving() || item.loading())).set(kind, document))
    }
    const binding = settings.bind(row, document, target.cachedDevMode)
    const tools = configDialogTools(client, name.split(".").pop()!, kind)
    if (index === 0) void binding.refresh()
    return <RaisedCard><Configuration onError={fail} searchRefresh={false} monacoLayout onExported={() => messageSuccess("success")}
        editorId={"opensearch-config-" + index} document={document}
      userFile={{ reloadNeeded: () => false }} language={index === 0 ? "yaml" : undefined}
      tools={{ ...tools, setMode: common => { void binding.refresh(); return tools.setMode(common) } }}
      commonPending={() => index === 0 && binding.blocked()}
      common={index === 0 ? () => <Common binding={binding} settings={settings} /> : undefined} /></RaisedCard>
  }
  function Log(p: { target?: Target }) {
    const log = p.target?.log ?? ""
    const kind = p.target ? p.target.id + ":" + log : ""
    return <LogView presentation="file" monacoLayout revealHint={logOpenHint} editorId="opensearch-log" label={log} missingFile={!log}
      read={cursor => client.readLog(kind, cursor)} reveal={() => client.revealLog(kind)}
      clear={cursor => client.clearConfirmedLog(kind, cursor)} fail={fail} />
  }
  function TargetView(p: { row: Installation; name?: string }) {
    const target = signal<Target | null>(null), error = signal("")
    let active = true
    cleanup(() => { active = false })
    async function load() {
      error.set("")
      try {
        const value = await client.specific("documentTarget", { bin: p.row.bin })
        if (!active) return
        if (p.name) settings.defaults(value)
        target.set(value)
      } catch (cause) {
        if (active) error.set(cause instanceof Error ? cause.message : String(cause))
      }
    }
    void load()
    return <If when={!!target()} else={
      <Empty label={error() || t("loading")} action={<If when={!!error()}>
        <Action label={t("retry")} onPress={() => void load()} />
      </If>} />
    }>
      <If when={!!p.name} else={<Log target={target()!} />}>
        <Editor row={p.row} name={p.name!} target={target()!} />
      </If>
    </If>
  }
  function File(p: { name?: string }) {
    return <Each of={list.current() ? [{ row: list.current()!, name: p.name }] : []}
      key={item => JSON.stringify([item.row.bin, item.row.version, item.name])}>
      {item => <TargetView row={item().row} name={item().name} />}
    </Each>
  }
  function Config() {
    settings.enterConfig()
    const name = signal(names[0])
    return <View class={CardAppearance().panel}>
      <View class={"h-[61.5px] justify-center px-[11px] pt-0.5 border-b " + CardAppearance().divider}>
        <Segments joined onCard id="opensearch-config-files" value={name()}
          items={names.map(value => ({ value, title: value }))} onChange={value => name.set(value)} />
      </View>
      <View class="flex-1 min-h-0 overflow-hidden p-2"><File name={name()} /></View>
    </View>
  }
  function Logs() {
    return <If when={!!list.current()} else={<Log />}><File /></If>
  }
  return {
    Config, Logs,
    dirty: () => [...documents().values()].some(item => item.dirty()),
    busy: () => settings.busy() || [...documents().values()].some(item => item.loading() || item.saving()),
    dispose: settings.dispose,
  }
}
