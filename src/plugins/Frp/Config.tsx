// FlyEnv c39c72d plugins/frp{c,s}/render/Config.vue, including 17206b68.
// Configuration belongs to the module directory even with no version installed.
import { cleanup, signal, Text, View } from "nsh"
import type { ConfigFile } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { Configuration } from "../../components/Conf"
import { confirm } from "../../components/UI"
import { DocumentController } from "../../core/Module/DocumentController"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import { profileRemoval, type Profiles } from "./Controller"

export function createDocuments(id: string, client: Pick<ModuleClient, "readConfig" | "configToolsFor">,
  save: (text: string, revision: string) => Promise<ConfigFile>, profiles?: Profiles) {
  function create(target: string) {
    const reloadNeeded = signal(false)
    const error = signal("")
    const document = new DocumentController({
      read: async () => {
        const file = await client.readConfig(target)
        error.set("")
        reloadNeeded.set(false)
        return file
      },
      save,
      discard: () => confirm(t("reload"), t("discard")),
      saved: file => { reloadNeeded.set(false); notify("saved", file.path) },
      fail: cause => {
        reloadNeeded.set(true)
        error.set(cause instanceof Error ? cause.message : String(cause))
        fail(cause)
      },
    })
    return { document, reloadNeeded, error }
  }
  const sessions = signal(new Map<string, ReturnType<typeof create>>())
  const busy = () => Array.from(sessions().values()).some(({ document }) => document.loading() || document.saving())
  const dirty = () => Array.from(sessions().values()).some(({ document }) => document.dirty())
  function Config(p: { name: string }) {
    const target = signal<string>()
    const error = signal("")
    let active = true
    cleanup(() => { active = false })
    async function prepare() {
      try {
        const name = profiles ? await profiles.target(p.name) : ""
        if (!active) return
        // Keep dirty drafts and in-flight I/O bound to their original profile.
        // Freshly mounted clean files must reflect external and proxy edits.
        const retained = new Map([...sessions()].filter(([, { document }]) =>
          document.saving() || document.loading() || document.dirty()))
        if (!retained.has(name)) retained.set(name, create(name))
        sessions.set(retained)
        target.set(name)
      } catch (cause) {
        if (active) error.set(cause instanceof Error ? cause.message : String(cause))
      }
    }
    void prepare()
    return <If when={target() !== undefined} else={
      <View class="flex-1">
        <Text class={error() ? "p-3 rounded bg-error-alert text-error-label text-sm" : "p-3 text-muted-foreground text-sm"}>
          {error() || t("loading")}
        </Text>
      </View>
    }>
      <File name={target()!} />
    </If>
  }
  function File(p: { name: string }) {
    const session = sessions().get(p.name)!
    return <>
      <If when={!!session.error() && !session.document.file()}>
        <Text class="p-3 rounded bg-error-alert text-error-label text-sm">{session.error()}</Text>
      </If>
      <Configuration editorId={id + "-config-editor"} fileCard language="ini" document={session.document}
        tools={client.configToolsFor(p.name)} userFile={{ reloadNeeded: session.reloadNeeded }} />
    </>
  }
  const removal = profileRemoval(name => sessions().get(name)?.document, name => {
    const remaining = new Map(sessions())
    remaining.delete(name)
    sessions.set(remaining)
  }, confirm)
  return { busy, dirty, removal, page: (name: string) => <Config name={name} /> }
}
