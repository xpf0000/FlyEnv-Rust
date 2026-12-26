import { Scroll, signal, Text, View, windowSize, type ScrollRef } from "nsh"
import { Sheet, Input } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { ModuleClient } from "../../bridge/ModuleClient"
import type { Installation } from "../../bridge"
import { Action, confirm, Field, font, IconButton, panel, Toggle } from "../../components/UI"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { SiteHeader, SiteCard, SiteEmptyRow, type SiteToolbarSlot } from "../../components/SiteTable"
import { SiteLinkDialog } from "../../components/SiteLinkDialog"
import { SiteRow } from "./SiteRow"
import type { Action as Operation, Catalog, Context, Operations, Site } from "./Wire"

registerMessages("tomcatSite", {
  domain: ["Domain", "域名"], comment: ["Comment", "备注"], search: ["Search", "搜索"],
  add: ["Add Site", "添加站点"], edit: ["Edit", "编辑"], remove: ["Delete", "删除"],
  root: ["Application base (appBase)", "应用根目录 (appBase)"], auto: ["Automatic SSL", "自动 SSL"],
  addContext: ["Add Context", "添加 Context"], file: ["File", "文件"], directory: ["Directory", "目录"],
  cert: ["Certificate", "证书"], key: ["Private key", "私钥"], port: ["Port", "端口"],
  skipped: ["Site saved. Domain resolution settings are pending. Tomcat was not restarted.", "站点已保存，域名解析设置尚未同步，Tomcat 未重启。"],
})
const text = (key: string) => t("tomcatSite." + key)
const blank = (): Site => ({
  isTop: false, projectPort: null, id: Date.now(), name: "", mark: "", root: "", url: "", envFile: "",
  useSSL: false, autoSSL: false, ssl: { cert: "", key: "" }, port: { tomcat: 80, tomcat_ssl: 443 },
  tomcat: { contexts: [], rewrite: { enabled: false, content: "" } },
})

// A Web registration can also require a restart of the running JVM.
// Check both the shared registry revision and the exact service generation.
export async function restartForWebSite(revision: string) {
  const client = new ModuleClient<Installation, Operations>("tomcat")
  const live = await client.status()
  if (live.state !== "running" || !live.bin) return
  if ((await client.specific("sites", {})).revision !== revision) return
  await client.restartSaved(live.bin, live.generation)
}

export function createTomcatSites(initialize: () => Promise<void>, refresh: () => void) {
  const client = new ModuleClient<Installation, Operations>("tomcat")
  const snapshot = signal<Catalog | undefined>(undefined)
  const query = signal("")
  const draft = signal<Site | undefined>(undefined)
  // The alternate project page can be rebuilt while handling a row action.
  // Keep the selected identity with the catalog, as for the edit drawer.
  const linkId = signal<number | undefined>(undefined)
  const linked = () => snapshot()?.items.find(site => site.id === linkId())
  const busy = signal(false)
  const dirty = signal(false)
  const error = signal("")
  let action: Operation = "add"
  const report = (e: unknown) => error.set(e instanceof Error ? e.message : String(e))
  const load = async () => {
    if (busy() || draft()) return false
    linkId.set(undefined)
    busy.set(true)
    try {
      await initialize()
      snapshot.set(await client.specific("sites", {}))
      error.set("")
      return true
    } catch (e) {
      error.set(t("operationFailed") + " · " + (e instanceof Error ? e.message : String(e)))
      return false
    }
    finally { busy.set(false) }
  }
  const open = (site?: Site) => {
    action = site ? "edit" : "add"
    dirty.set(false)
    error.set("")
    draft.set(site ?? blank())
  }
  const close = async () => {
    if (busy() || (dirty() && !await confirm(t("modified"), t("discard")))) return
    draft.set(undefined)
    dirty.set(false)
    error.set("")
  }
  const save = async (op: Operation, site: Site, sync: () => Promise<boolean>) => {
    const base = snapshot()
    if (!base || busy()) return
    busy.set(true)
    try {
      if (op === "del" && !await confirm(text("remove"), site.name)) return
      const result = await client.specific("saveSite", { action: op, revision: base.revision,
        site: { ...site, name: site.name.trim(), mark: site.mark.trim(), root: site.root.trim() } })
      snapshot.set(result)
      dirty.set(false)
      draft.set(undefined)
      error.set(result.warning ?? "")
      const synced = await sync()
      if (!result.restart) return
      if (result.warning || !synced) { error.set([result.warning, text("skipped")].filter(Boolean).join("\n")); return }
      try {
        const latest = await client.specific("sites", {})
        if (latest.revision !== result.revision) { error.set(t("modified")); return }
        await client.restartSaved(result.restart.bin, result.restart.generation)
      } finally { refresh() }
    } catch (e) { report(e) }
    finally { busy.set(false) }
  }
  const move = async (id: number, isTop: boolean, index: number) => {
    const base = snapshot()
    if (!base || busy()) return
    busy.set(true)
    try { snapshot.set(await client.specific("positionSite", { revision: base.revision, id, isTop, index })) }
    catch (e) { report(e) }
    finally {
      sorting.set(undefined)
      busy.set(false)
    }
  }
  const edit = (patch: Partial<Site>) => {
    if (!draft() || busy()) return
    dirty.set(true)
    draft.set({ ...draft()!, ...patch })
  }
  const folded = signal<number[]>([])
  const sorting = signal<{ id: number; top: boolean; index: number } | undefined>(undefined)
  const items = () => {
    const filter = query().trim()
    const ordered = [...(snapshot()?.items ?? [])]
    const preview = sorting()
    if (preview) {
      const from = ordered.findIndex(site => site.id === preview.id)
      if (from >= 0) {
        const [site] = ordered.splice(from, 1)
        const first = preview.top ? 0 : ordered.filter(item => item.isTop).length
        ordered.splice(first + preview.index, 0, site)
      }
    }
    const rows = ordered.filter(row => row.name.includes(filter) || row.mark.includes(filter))
    const names = new Set(rows.map(row => row.name))
    const children = new Map<string, Site[]>()
    for (const row of rows) {
      let parent = row.name
      do { parent = parent.includes(".") ? parent.slice(parent.indexOf(".") + 1) : "" }
      while (parent && !names.has(parent))
      const group = children.get(parent) ?? []
      group.push(row)
      children.set(parent, group)
    }
    const result: { site: Site; depth: number; branch: boolean }[] = []
    function append(name: string, depth: number) {
      const group = children.get(name) ?? []
      children.delete(name)
      for (const site of group) {
        result.push({ site, depth, branch: children.has(site.name) })
        if (!folded().includes(site.id)) append(site.name, depth + 1)
      }
    }
    append("", 0)
    return result
  }
  const Errors = () => <If when={!!error()}><Text class="select-text text-sm text-destructive">{error()}</Text></If>
  function Editor(p: { sync(): Promise<boolean> }) {
    const initial = draft()!
    const site = () => draft() ?? initial
    const config = () => site().tomcat
    const contexts = () => config().contexts
    const replace = (rows: Context[]) => edit({ tomcat: { ...config(), contexts: rows } })
    const update = (id: string, patch: Partial<Context>) =>
      replace(contexts().map(c => c.id === id ? { ...c, ...patch } : c))
    const rewrite = (patch: Partial<Site["tomcat"]["rewrite"]>) =>
      edit({ tomcat: { ...config(), rewrite: { ...config().rewrite, ...patch } } })
    const choose = async (id: string, file: boolean, before: string, change: (v: string) => void) => {
      const target = draft()
      const path = await (file ? FlyEnv.chooseConfigPath(before) : FlyEnv.chooseConfigDirectory(before))
      if (!path || draft() !== target) return
      change(path)
      if (id !== "root") return
      const candidates = await client.specific("appBaseContexts", { root: path }).catch(() => [])
      if (!draft() || draft()?.id !== target?.id || draft()?.root !== path) return
      const existing = new Set(contexts().map(c => c.path))
      const additions = candidates.filter(c => !existing.has(c.path))
      const now = Date.now()
      if (additions.length) replace([...contexts(), ...additions.map((c, i) => ({ ...c, id: String(now) + "C" + i }))])
    }
    function Row(p: { id: string; title: string; value: string; change(v: string): void; dir?: boolean; file?: boolean }) {
      return <View class="gap-1">
        <Text class={font}>{p.title}</Text>
        <View class="flex-row items-center gap-2">
          <View class="flex-1"><Field id={"tc-" + p.id} value={p.value} placeholder={p.title} disabled={busy()} onChange={p.change} /></View>
          <If when={p.dir}><Action label={text("directory")} disabled={busy()} onPress={() => void choose(p.id, false, p.value, p.change).catch(fail)} /></If>
          <If when={p.file}><Action label={text("file")} disabled={busy()} onPress={() => void choose(p.id, true, p.value, p.change).catch(fail)} /></If>
        </View>
      </View>
    }
    const title = text(action === "add" ? "add" : "edit")
    return <Sheet open side="right" onOpenChange={event => { if (!event.open) void close() }}
      accessibilityLabel={title} backdropClass="bg-overlay" popupClass="bg-card"
      popupStyle={{ width: Math.min(500, windowSize().width - 20) }}>
      <View class="min-h-0 flex-1">
        <View class="flex-row items-center gap-3 border-b border-border p-3">
          <IconButton name="close" id="tc-close" label={t("close")} disabled={busy()} onPress={() => void close()} />
          <Text class="flex-1 text-base font-semibold text-foreground">{title}</Text>
          <Action id="tc-save" label={t("save")} disabled={busy()} onPress={() => void save(action, site(), p.sync)} />
        </View>
        <Errors />
        <Scroll class="min-h-0 flex-1"><View class="gap-3 p-4">
          <Row id="domain" title={text("domain")} value={site().name} change={name => edit({ name })} />
          <Row id="mark" title={text("comment")} value={site().mark} change={mark => edit({ mark })} />
          <Row dir id="root" title={text("root")} value={site().root} change={root => edit({ root })} />
          <Action id="tc-context" label={text("addContext")} disabled={busy()}
            onPress={() => replace([...contexts(), { id: String(Date.now()), path: "", docBase: "" }])} />
          <Each of={contexts()} key={c => c.id}>{c => <View class="gap-2 rounded border border-border p-2">
            <Row id={"path-" + c().id} title="Context path" value={c().path} change={path => update(c().id, { path })} />
            <Row dir file id={"base-" + c().id} title="docBase" value={c().docBase} change={docBase => update(c().id, { docBase })} />
            <Action label={text("remove")} disabled={busy()} onPress={() => replace(contexts().filter(row => row.id !== c().id))} />
          </View>}</Each>
          <View class="flex-row items-center gap-3"><Text class={font}>Rewrite</Text>
            <Toggle id="tc-rewrite" label="Rewrite" checked={config().rewrite.enabled} disabled={busy()}
            onChange={() => rewrite({ enabled: !config().rewrite.enabled })} /></View>
          <If when={config().rewrite.enabled}><Input testID="tc-rules" multiline autoCorrect={false} readonly={busy()}
            class="h-32 rounded border border-border p-2 text-sm text-foreground" value={config().rewrite.content}
            onChange={({ value }) => rewrite({ content: value })} /></If>
          <Row id="http" title={"HTTP " + text("port")} value={String(site().port.tomcat || "")}
            change={v => edit({ port: { ...site().port, tomcat: Number(v) } })} />
          <View class="flex-row items-center gap-3"><Text class={font}>SSL</Text>
            <Toggle id="tc-ssl" label="SSL" checked={site().useSSL} disabled={busy()} onChange={() => edit({ useSSL: !site().useSSL })} /></View>
          <If when={site().useSSL}>
            <View class="flex-row items-center gap-3"><Text class={font}>{text("auto")}</Text>
            <Toggle id="tc-auto" label={text("auto")} checked={site().autoSSL} disabled={busy()} onChange={() => edit({ autoSSL: !site().autoSSL })} /></View>
            <If when={!site().autoSSL}>
              <Row file id="cert" title={text("cert")} value={site().ssl.cert} change={cert => edit({ ssl: { ...site().ssl, cert } })} />
              <Row file id="key" title={text("key")} value={site().ssl.key} change={key => edit({ ssl: { ...site().ssl, key } })} />
            </If>
            <Row id="https" title={"HTTPS " + text("port")} value={String(site().port.tomcat_ssl || "")}
              change={v => edit({ port: { ...site().port, tomcat_ssl: Number(v) } })} />
          </If>
        </View></Scroll>
      </View>
    </Sheet>
  }
  function Page(p: { selector: SiteToolbarSlot; sync(): Promise<boolean> }) {
    let table!: ScrollRef
    let height = 0
    const preview = (id: number, top: boolean, index: number) => {
      sorting.set({ id, top, index })
      const at = items().findIndex(row => row.site.id === id)
      if (at >= 0) table.scrollTo({ y: Math.max(0, (at + 0.5) * 55 - height / 2), animated: true })
    }
    return <View class="min-h-0 min-w-0 flex-1">
      {p.selector({
        total: () => (snapshot()?.items.length ?? 0) + (snapshot()?.otherNames.length ?? 0),
        disabled: () => busy() || !snapshot(), add: () => open(), refresh: load, loading: busy,
      })}
      <SiteCard>
      <SiteHeader id="tc-search" site={t("tcRow.site")} comment={text("comment")} action={t("tcRow.action")}
        value={query()} placeholder={text("search")} onChange={query.set} />
      <If when={!draft()}><Errors /></If>
      <Scroll ref={table} bounces={false} onLayout={({ bounds }) => { height = bounds.size.height }} class="min-h-0 flex-1">
        <If when={!busy() && !error() && !items().length}><SiteEmptyRow /></If>
        <Each of={items()} key={row => row.site.id}>{row =>
          <SiteRow client={client} site={row().site} depth={row().depth} catalog={snapshot()!} busy={busy()}
            branch={row().branch} collapsed={folded().includes(row().site.id)}
            toggle={() => {
              const id = row().site.id
              folded.update(ids => ids.includes(id) ? ids.filter(value => value !== id) : [...ids, id])
            }}
            preview={(top, index) => preview(row().site.id, top, index)}
            endPreview={() => sorting.set(undefined)} links={() => linkId.set(row().site.id)}
            edit={() => open(row().site)} remove={() => void save("del", row().site, p.sync)}
            move={(top, index) => void move(row().site.id, top, index)} quick={row => void save("edit", row, p.sync)} />
        }</Each>
      </Scroll>
      </SiteCard>
      <If when={!!linked()}>
        {/* Host/Link.vue uses projectPort here, unlike the row's QR and primary URL. */}
        <SiteLinkDialog prefix="tc" closeId="tc-popup-close" close={() => linkId.set(undefined)}
          links={[{url:"http://127.0.0.1:" + (linked()!.projectPort ?? "undefined") + "/"}]} />
      </If>
      <If when={!!draft()}><Editor sync={p.sync} /></If>
    </View>
  }
  return { Page, busy, dirty, load }
}
