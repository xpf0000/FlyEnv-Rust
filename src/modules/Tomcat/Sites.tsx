import { tomcatFiles, type FileAccess } from "./Files"
import { platform, Scroll, signal, Text, View, windowSize, type ScrollRef } from "nsh"
import { Button, Sheet, Input } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { ModuleClient } from "../../bridge/ModuleClient"
import { BackendError, helperOperationError, type Installation } from "../../bridge"
import { Action, button, confirm, Glyph } from "../../components/UI"
import { formGroup, formHeading, Setting, SiteDrawerHeader, SiteLine, SitePathLine } from "../../components/SiteForm"
import { fail, messageError, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { SiteHeader, SiteCard, SiteEmptyRow, type SiteToolbarSlot } from "../../components/SiteTable"
import { SiteLinkDialog } from "../../components/SiteLinkDialog"
import { SiteRow } from "./SiteRow"
import { validateSite } from "./SiteValidation"
import { bindDeployment, type CompleteTrust } from "./Deployment"
import type { Action as Operation, Catalog, Context, Operations, Site } from "./Wire"

registerMessages("tomcatSite", {
  domain: ["Hostname (Example: mydomain.tld)", "站点域名 (Example: mydomain.tld)"], comment: ["Comment", "备注"], search: ["Search", "搜索"],
  add: ["Add", "添加"], edit: ["Edit", "编辑"], remove: ["Delete", "删除"],
  root: ["Tomcat appBase", "Tomcat 应用基础目录"], auto: ["Auto SSL Certificates", "自动管理证书"],
  ssl: ["SSL", "SSL证书"], contexts: ["Application mappings", "应用映射"], none: ["None", "无"],
  contextPath: ["Context path", "Context 路径"], docBase: ["Application path (docBase)", "应用路径（docBase）"],
  rewrite: ["Tomcat rewrite", "Tomcat 重写规则"],
  addContext: ["Add Context", "添加 Context"], file: ["File", "文件"], directory: ["Directory", "目录"],
  port: ["Port", "端口"],
  samePortTips: ["A site with the same domain and listening port already exists. Use a different port to add another site with the same domain.", "已存在相同域名且监听端口相同的站点。使用不同的端口即可添加同名站点。"],
  trustFailed: ["Site saved. Could not confirm system trust for the automatic SSL certificate.", "站点已保存。未能确认系统是否信任自动生成的 SSL 证书。"],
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
export async function restartForWebSite(revision: string, current: () => boolean,
  completeTrust: CompleteTrust, enableWriter?: () => Promise<boolean>) {
  const client = new ModuleClient<Installation, Operations>("tomcat")
  bindDeployment(client, current, completeTrust, enableWriter, fail)
  const live = await client.status()
  if (live.state !== "running" || !live.bin) return
  if ((await client.specific("sites", {})).revision !== revision) return
  await client.restartSaved(live.bin, live.generation)
}

export function createTomcatSites(initialize: () => Promise<void>, refresh: () => void,
  enableWriter?: () => Promise<boolean>, completeTrust?: CompleteTrust, isCurrent = () => true, access?: FileAccess) {
  const client = new ModuleClient<Installation, Operations>("tomcat")
  bindDeployment(client, isCurrent, completeTrust, enableWriter, fail)
  const files = tomcatFiles(client, access)
  const snapshot = signal<Catalog | undefined>(undefined)
  const query = signal("")
  const draft = signal<Site | undefined>(undefined)
  // The alternate project page can be rebuilt while handling a row action.
  // Keep the selected identity with the catalog, as for the edit drawer.
  const linkId = signal<number | undefined>(undefined)
  const linked = () => snapshot()?.items.find(site => site.id === linkId())
  const busy = signal(false)
  const loading = signal(false)
  const dirty = signal(false)
  const error = signal("")
  let action: Operation = "add"
  const report = (e: unknown) => error.set(e instanceof Error ? e.message : String(e))
  const load = async () => {
    if (busy() || draft()) return false
    linkId.set(undefined)
    busy.set(true)
    loading.set(true)
    try {
      await initialize()
      snapshot.set(await client.specific("sites", {}))
      error.set("")
      return true
    } catch (e) {
      error.set(t("operationFailed") + " · " + (e instanceof Error ? e.message : String(e)))
      return false
    }
    finally { loading.set(false); busy.set(false) }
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
      const saved = await client.specific("saveSite", { action: op, revision: base.revision, trustRepairs: true,
        ...(op !== "del" && site.useSSL && site.autoSSL ? { trustCertificate: true } : {}),
        site: { ...site, name: site.name.trim(), mark: site.mark.trim(), root: site.root.trim(),
          ssl: { cert: site.ssl.cert.trim(), key: site.ssl.key.trim() } } })
      const result = saved.certificateRequest && completeTrust ? await completeTrust(saved) : saved
      snapshot.set(result)
      dirty.set(false)
      draft.set(undefined)
      error.set(result.warning ?? "")
      if (result.certificateError) {
        const failure = helperOperationError(result.certificateError, result.certificateNeedsHelper)
        notify("tomcatSite.trustFailed", failure.message, true)
      }
      // Preserve the saved registration. A refused trust request does not
      // replay the save and does not suppress the independent hosts result.
      if (result.certificateNeedsHelper) void enableWriter?.()
      const synced = await sync()
      if (!result.restart) return
      if (result.warning || !synced) { error.set([result.warning, text("skipped")].filter(Boolean).join("\n")); return }
      try {
        const latest = await client.specific("sites", {})
        if (latest.revision !== result.revision) { error.set(t("modified")); return }
        try { await client.restartSaved(result.restart.bin, result.restart.generation) }
        finally {
          if (isCurrent()) {
            try {
              const after = await client.specific("sites", {})
              if (isCurrent() && snapshot()?.revision === result.revision && after.revision !== result.revision) snapshot.set(after)
            } catch (cause) { if (isCurrent()) report(cause) }
          }
        }
      } finally { refresh() }
    } catch (e) {
      if (e instanceof BackendError && e.code === "samePort") messageError(text("samePortTips"))
      else report(e)
    } finally { busy.set(false) }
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
    const choose = async (id: string, kind: "file" | "entry" | "directory", before: string, change: (v: string) => void) => {
      const target = draft()
      const path = await (kind === "entry" ? FlyEnv.chooseConfigEntry(before)
        : kind === "file" ? FlyEnv.chooseConfigPath(before) : FlyEnv.chooseConfigDirectory(before))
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
    // Tomcat/Edit.vue uses the same navigation, fields and switches as
    // Host/Edit.vue. The automatic certificate row has no help popover here.
    const submitted = signal<{ item: Site; invalid: Set<string> } | undefined>(undefined)
    const invalid = (key: string) => submitted()?.item === site() && !!submitted()?.invalid.has(key)
    const submit = () => {
      if (busy()) return
      const checked = validateSite(site(), snapshot()?.items ?? [])
      if (checked.name !== site().name) edit({ name: checked.name })
      error.set("")
      submitted.set({ item: site(), invalid: checked.invalid })
      if (!checked.invalid.size) void save(action, site(), p.sync)
    }
    const group = formGroup + " p-5"
    const section = "h-[66.5px] px-[10px] flex-row items-center justify-between"
    function PathRow(r: { id: string; title: string; value: string; change(v: string): void; context?: boolean; invalid?: boolean }) {
      const current = () => r.value || (r.context ? site().root : "")
      const pick = (kind: "file" | "directory" | "entry") => void choose(r.id, kind, current(), r.change).catch(fail)
      const file = !r.context && r.id !== "root"
      return <SitePathLine id={"tc-" + r.id} chooseId={"tc-choose-" + r.id}
        chooseLabel={text(file ? "file" : r.context && platform.os === "macos" ? "docBase" : "directory")}
        compact={r.context} invalid={r.invalid} value={r.value} placeholder={r.title} disabled={busy()} change={r.change}
        choose={() => pick(file ? "file" : r.context && platform.os === "macos" ? "entry" : "directory")}
        secondary={r.context && platform.os !== "macos"
          ? <Action label={text("file")} disabled={busy()} onPress={() => pick("file")} /> : undefined} />
    }
    function Port(r: { tls?: boolean }) {
      const key = r.tls ? "tomcat_ssl" : "tomcat"
      const name = r.tls ? "Tomcat SSL" : "Tomcat"
      return <View class="flex-row items-end gap-10 mb-5">
        <Text class="w-[100px] text-base text-foreground dark:text-form-line">{name}</Text>
        <View class="min-w-0 flex-1">
          <SiteLine kind="port" id={r.tls ? "tc-https" : "tc-http"} label={name} placeholder={r.tls ? "default: 443" : "default: 80"}
            value={String(site().port[key] || "")} invalid={invalid(r.tls ? "https" : "http")}
            disabled={busy()} change={v => edit({ port: { ...site().port, [key]: Number(v) } })} />
        </View>
      </View>
    }
    const title = text(action === "add" ? "add" : "edit")
    return <Sheet open side="right" onOpenChange={event => {
        if (!event.open && event.reason !== "pressOutside" && event.reason !== "backdropPress") void close()
      }} accessibilityLabel={title} backdropClass="bg-black/50" popupClass="bg-form-surface shadow-lg"
      popupStyle={{ width: Math.min(500, windowSize().width) }}>
      <View class="min-h-0 flex-1">
        <SiteDrawerHeader cancelId="tc-close" saveId="tc-save" title={title} busy={busy()} close={() => void close()}
          save={submit} />
        <Errors />
        <Scroll testID="tc-edit-scroll" bounces={false} class="min-h-0 flex-1"><View class="p-3">
          <View class={group}>
            <SiteLine id="tc-domain" placeholder={text("domain")} value={site().name} disabled={busy()}
              invalid={invalid("domain")} change={name => edit({ name })} />
            <View class="mt-[15px] mb-[10px]">
              <SiteLine id="tc-mark" placeholder={text("comment")} value={site().mark} disabled={busy()} change={mark => edit({ mark })} />
            </View>
            <View class="my-5">
              <PathRow id="root" title={text("root")} value={site().root} invalid={invalid("root")}
                change={root => edit({ root })} />
            </View>
          </View>
          <View class={section}>
            <Text class={formHeading}>{text("contexts")}</Text>
            <Button testID="tc-context" accessibilityLabel={text("addContext")} class={button + " size-5"} disabled={busy()}
              onPress={() => replace([...contexts(), { id: String(Date.now()), path: "/", docBase: "" }])}>
              <Glyph name="Plus" size={14} />
            </Button>
          </View>
          <View class={group + " gap-3"}>
            <If when={!contexts().length}><Text class="text-center text-base text-foreground dark:text-form-line">{text("none")}</Text></If>
            <Each of={contexts()} key={c => c.id}>{c => <View class="min-w-0 flex-row items-center gap-2">
              <Button class={button + " size-5"} accessibilityLabel={text("remove")} disabled={busy()}
                onPress={() => replace(contexts().filter(row => row.id !== c().id))}>
                <Glyph name="Delete" size={14} />
              </Button>
              <View class="w-28 min-w-20 shrink">
                <SiteLine id={"tc-path-" + c().id} placeholder={text("contextPath")} value={c().path} disabled={busy()}
                  invalid={invalid("path-" + c().id)} change={path => update(c().id, { path })} />
              </View>
              <View class="min-w-0 flex-1">
                <PathRow context id={"base-" + c().id} title={text("docBase")} value={c().docBase}
                  invalid={invalid("base-" + c().id)} change={docBase => update(c().id, { docBase })} />
              </View>
            </View>}</Each>
          </View>
          <View class={section}><Text class={formHeading}>{text("rewrite")}</Text></View>
          <View class={group}>
            <Setting id="tc-rewrite" label={text("rewrite")} checked={config().rewrite.enabled} disabled={busy()}
              change={() => rewrite({ enabled: !config().rewrite.enabled })} />
            <If when={config().rewrite.enabled}>
              <Input testID="tc-rules" multiline autoCorrect={false} readonly={busy()}
                class="mt-4 h-32 rounded border border-form-border p-2 text-sm text-foreground" value={config().rewrite.content}
                onChange={({ value }) => rewrite({ content: value })} />
            </If>
          </View>
          <View class={section}><Text class={formHeading}>{text("port")}</Text></View>
          <View class={group}><Port /></View>
          <View class={section}><Text class={formHeading}>{text("ssl")}</Text></View>
          <View class={group}>
            <Setting id="tc-ssl" label="SSL" checked={site().useSSL} disabled={busy()} change={() => edit({ useSSL: !site().useSSL })} />
            <If when={site().useSSL}>
              <View class="mt-3"><Setting id="tc-auto" label={text("auto")} checked={site().autoSSL}
                disabled={busy()} change={() => edit({ autoSSL: !site().autoSSL })} /></View>
              <If when={!site().autoSSL}>
                <View class="mt-5">
                  <PathRow id="cert" title="cert" value={site().ssl.cert} invalid={invalid("cert")}
                    change={cert => edit({ ssl: { ...site().ssl, cert } })} />
                </View>
                <View class="my-5">
                  <PathRow id="key" title="cert key" value={site().ssl.key} invalid={invalid("key")}
                    change={key => edit({ ssl: { ...site().ssl, key } })} />
                </View>
              </If>
              <Port tls />
            </If>
          </View>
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
        hasSites: () => !!snapshot()?.hasSites,
        disabled: () => busy() || !snapshot(), add: () => open(), refresh: load, loading,
      })}
      <SiteCard>
      <SiteHeader id="tc-search" site={t("tcRow.site")} comment={text("comment")} action={t("tcRow.action")}
        value={query()} placeholder={text("search")} onChange={query.set} />
      <If when={!draft()}><Errors /></If>
      <Scroll ref={table} bounces={false} onLayout={({ bounds }) => { height = bounds.size.height }} class="min-h-0 flex-1">
        <If when={!busy() && !error() && !items().length}><SiteEmptyRow /></If>
        <Each of={items()} key={row => row.site.id}>{row =>
          <SiteRow client={client} files={files} site={row().site} depth={row().depth} catalog={snapshot()!} busy={busy()}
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
