import { Image, reduceMotion, signal, View } from "nsh"
import { Button } from "nsh/base"
import { BackendError, type Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { Action, button, confirm, Empty, Segments, Tip } from "../../components/UI"
import { icon } from "../../components/UI/icons"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { AiCliId } from "./Catalog"
import { commonSettings } from "./Common"
import type { ConfigPath, Operations } from "./Wire"

const identity = (file: ConfigPath) => JSON.stringify([file.index, file.path])
const value = (file: ConfigPath) => "ai-config-" + file.index

export function createAiConfig(id: AiCliId, client: ModuleClient<Installation, Operations>, current: () => boolean,
  refresh: () => Promise<unknown>, loading: () => boolean, files: () => ConfigPath[]) {
  const selected = signal("")
  const file = () => files().find(row => row.path === selected()) ?? files()[0]
  const documents = new Map<string, ReturnType<typeof create>>()
  let disposed = false
  const alive = () => !disposed && current()

  function create(row: ConfigPath) {
    const target = identity(row)
    const reloadNeeded = signal(false)
    const document = new DocumentController({
      read: async () => {
        const next = await client.readConfig(target)
        reloadNeeded.set(false)
        return next
      },
      save: client.saveConfig,
      discard: () => confirm(t("reload"), t("discard")),
      saved: () => { reloadNeeded.set(false); if (alive()) notify("success") },
      missingMessage: error => error instanceof BackendError && ["missing", "permission", "ownership"].includes(error.code)
        ? t("aiConfig.missing") : undefined,
      fail: error => { reloadNeeded.set(true); if (alive()) fail(error) },
    })
    const common = row.index === 0 ? commonSettings(id, client, document, alive) : undefined
    if (common) {
      // Configuration remounts a clean user file by re-reading it. Until the
      // debounce commits to the draft, the form itself owns unsaved edits.
      const dirty = document.dirty
      document.dirty = () => dirty() || common.pending()
    }
    return { document, common, reloadNeeded }
  }
  const request = async () => {
    if (!alive() || loading()) return
    const before = file()
    try {
      await refresh()
      if (!alive() || !before || !file() || identity(file()) !== identity(before)) return
      const doc = documents.get(identity(before))
      if (!doc?.common?.pending() && !doc?.document.dirty()) await doc?.document.load()
    } catch (error) {
      if (alive()) fail(error)
    }
  }
  function Header() {
    return <View class="h-[61px] shrink-0 px-3 flex-row items-center justify-between border-b border-border">
      <View class="flex-row items-center shrink">
        <Segments joined onCard id="ai-config-files" value={value(file())}
          items={files().map(item => ({ value: value(item), title: item.name }))}
          onChange={key => {
            const next = files().find(option => value(option) === key)
            if (next) selected.set(next.path)
          }} />
      </View>
      <Button testID="ai-config-refresh" accessibilityLabel={t("refresh")} tooltip={<Tip text={t("refresh")} />}
        class={button + " size-8 group"} disabled={loading()} onPress={() => void request()}>
        <Image src={icon("icon_refresh")} class={"size-6 tint-foreground group-hover:tint-primary" +
          (loading() && !reduceMotion() ? " animate-spin" : "")} />
      </Button>
    </View>
  }
  function page() {
    return <If when={!!file()} else={<Empty label={t(loading() ? "loading" : "unavailable")}
      action={<Action label={t("retry")} disabled={loading()} onPress={() => void request()} />} />}>
      <Each of={file() ? [file()] : []} key={identity}>{entry => {
        const row = entry()
        const target = identity(row)
        const state = documents.get(target) ?? create(row)
        documents.set(target, state)
        const { document, reloadNeeded, common } = state
        const Common = common?.Common
        return <Configuration editorId="ai-config-editor" header={<Header />}
          document={document} tools={client.configToolsFor(target)} userFile={{ reloadNeeded }}
          language={row.name.endsWith(".toml") ? "ini" : "json"}
          commonPending={common?.pending}
          common={Common ? setValid => <If when={!!document.file()} else={<View class="flex-1 min-h-0" />}>
            <Common setValid={setValid} />
          </If> : undefined} />
      }}</Each>
    </If>
  }
  return {
    page,
    dirty: () => [...documents.values()].some(entry => entry.document.dirty()),
    inUse: () => [...documents.values()].some(entry => entry.document.saving() || entry.document.loading() || entry.common?.pending()),
    dispose: () => {
      disposed = true
      for (const entry of documents.values()) entry.common?.dispose()
      documents.clear()
    },
  }
}
