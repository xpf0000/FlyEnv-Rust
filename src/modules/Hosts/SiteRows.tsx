import { serverLabels, type SiteConfigMenu } from "./SiteVhost"
import { Image, platform, signal, Text, View, type JSX } from "nsh"
import { Button, HoverCard, Input } from "nsh/base"
import linkIcon from "../../../assets/icons/tomcat-link.svg"
import { SiteActionMenu, SiteSort, siteTextColor, type SiteMenuEntry } from "../../components/SiteTable"
import { UrlQr } from "../../components/UI/UrlQr"
import { SiteLinkDialog, type SiteLink } from "../../components/SiteLinkDialog"
import { ChoiceField, font } from "../../components/UI"
import { fail } from "../../core/Notification"
import type { Installation } from "../../bridge"
import { siteText as text } from "./lang"
import type { Site, SiteDraft, SiteList } from "./Wire"

export const minWebPort = platform.os === "linux" ? 1 : 1024

interface Entry { site: Site; depth: number; branch: boolean }

// Host/ListTable.vue groups after filtering. Keep distinct same-name sites (#700)
// and assign descendants only to the first matching parent.
export function siteRows(sites: Site[], search: string, folded: Set<string>): Entry[] {
  search = search.trim()
  const visible = sites.filter(row => row.name.includes(search) || row.details?.mark?.includes(search))
  const first = new Map<string, string>()
  for (const site of visible) if (!first.has(site.name)) first.set(site.name, site.id)
  const children = new Map<string | undefined, Site[]>()
  for (const site of visible) {
    let parent: string | undefined
    let suffix = site.name
    while (!parent && suffix.includes(".")) {
      suffix = suffix.slice(suffix.indexOf(".") + 1)
      parent = first.get(suffix)
    }
    const rows = children.get(parent) ?? []
    rows.push(site)
    children.set(parent, rows)
  }
  const entries: Entry[] = []
  function append(parent: string | undefined, depth: number) {
    for (const site of children.get(parent) ?? []) {
      entries.push({ site, depth, branch: children.has(site.id) })
      if (!folded.has(site.id)) append(site.id, depth + 1)
    }
  }
  append(undefined, 0)
  return entries
}

export interface SiteActions {
  load(id: string, revision: string, href: string): Promise<string>
  save(id: string, revision: string, href: string): Promise<void>
  reveal?(id: string, revision: string): Promise<boolean>
}

// Web-site QR generation and Finder selection have separate platform routes.
export function siteActions(actions: Required<SiteActions>): SiteActions | undefined {
  if (platform.os === "macos") return actions
  if (platform.os === "windows") return { load: actions.load, save: actions.save }
  return undefined
}

export function SiteCells(p: {
  actions?: SiteActions
  sort?: { preview(revision:string, id:string, top:boolean, index:number): void; close():void }
  deleting?: boolean
  edit?(): void
  config?: SiteConfigMenu
  log?(site: Site): void
  cron?(site: Site): void
  park?(): void
  remove?(): void
  links(): void
  primary?: { active: boolean; prefix: string; suffix: string; enabled: boolean; visit(): void }
  row: Entry
  snapshot: SiteList
  busy: boolean
  folded: boolean
  toggle(): void
  runningPhp?: string[]
  versions: Installation[]
  lookup(): void
  save(revision: string, id: string, site: SiteDraft): Promise<boolean>
}) {
  const editing = signal<{ revision: string; initial: Site; name: string; mark: string; runtime: string } | undefined>(undefined)
  const row = () => p.row.site
  const id = row().id
  const href = () => p.primary!.prefix + row().name + p.primary!.suffix
  const sorting = signal<{ revision:string; top:boolean; index:number } | undefined>(undefined)
  const group = (pinned: boolean) => p.snapshot.items.filter(site => !site.legacyReview && !!site.isTop === pinned)
  const sortStart = () => {
    const top = !!row().isTop
    sorting.set({revision:p.snapshot.revision, top, index:group(top).findIndex(site => site.id === id)})
  }
  const sortPreview = (top: boolean, index: number) => {
    const current = sorting()
    if (!current) return
    sorting.set({...current, top, index})
    p.sort?.preview(current.revision, id, top, index)
  }
  const sortEnd = () => {
    sorting.set(undefined)
    p.sort?.close()
  }
  function Name() {
    return <View class="group flex-row items-center min-w-0 px-2 py-[3px]">
      <Image src={linkIcon} class={"size-[18px] mr-2 " + (p.primary?.active ? "tint-success" : "tint-foreground dark:tint-dialog-foreground group-hover:tint-primary")} />
      <Text class={siteTextColor + " group-hover:text-primary"}>{p.primary?.prefix}</Text>
      <Text class={siteTextColor + " shrink group-hover:text-primary"} style={{ numberOfLines: 1, textOverflow:"ellipsis" }}>{row().name}</Text>
      <Text class={siteTextColor + " group-hover:text-primary"}>{p.primary?.suffix}</Text>
    </View>
  }
  const entries = (): SiteMenuEntry[] => {
    const items: SiteMenuEntry[] = []
    const reveal = p.actions?.reveal
    if (reveal && !row().legacyReview && row().root) items.push({
      id:"site-reveal-"+id, icon:"folder", title:text("open"),
      run:() => void reveal(id, p.snapshot.revision).catch(fail),
    })
    if (p.edit) items.push({id:"site-edit-"+id, icon:"edit", title:text("editAction"), run:p.edit})
    if (!row().legacyReview) {
      if (p.park) items.push({id:"site-park-"+id, icon:"subsite", title:text("park"), run:p.park})
      items.push({id:"site-links-"+id, icon:"link", title:text("links"), run:p.links})
      for (const engine of ["nginx","caddy","apache","frankenphp"] as const) {
        if (!p.config?.installed(engine)) continue
        const label = serverLabels[engine]
        items.push({id:"site-config-"+engine+"-"+id, icon:"config", title:text("vhost")+" - "+label,
          run:() => p.config!.show({ title:text("vhostTitle"),
            target:{engine,site:{id,revision:p.snapshot.revision}} })})
      }
      if (p.log) items.push({id:"site-log-"+id, icon:"log", title:text("log"), run:() => p.log!(row())})
      if (p.sort) items.push({id:"site-sort-"+id, icon:"sort", title:text("sort"), run:sortStart})
      if (p.cron) items.push({id:"site-cron-"+id, icon:"log", title:text("cron"), run:() => p.cron!(row())})
    }
    if (p.remove) items.push({id:"site-remove-"+id, icon:"trash", title:text("deleteSite"), run:p.remove})
    return items
  }
  const runtime = (site: Site) => site.phpBin || (site.phpVersion ? "legacy-" + site.phpVersion : "static")
  const short = (version: string) => version.split(".").slice(0,2).join(".")
  const phpVersion = (site: Site) => {
    const full = p.versions.find(item => item.bin === site.phpBin)?.version ?? site.details?.phpVersionFull
    if (site.phpBin && full) return short(full)
    return site.phpVersion ? (site.phpVersion / 10).toFixed(1) : site.phpBin ? "—" : text("static")
  }
  const phpActive = () => p.runningPhp?.some(version => short(version) === phpVersion(row()))
  const choices = () => [
    { value: "static", title: text("static") },
    ...p.versions.map(item => ({ value: item.bin, title: short(item.version) })),
    ...(runtime(row()) !== "static" && !p.versions.some(item => item.bin === runtime(row()))
      ? [{ value: runtime(row()), title: row().phpBin || phpVersion(row()) }] : []),
  ]
  const start = (count: number) => {
    if (count !== 2 || editing() || p.busy || row().legacyReview) return
    editing.set({ revision: p.snapshot.revision, initial: row(), name: row().name,
      mark: row().details?.mark ?? "", runtime: runtime(row()) })
    p.lookup()
  }
  const duplicate = () => {
    const name = editing()?.name.trim() ?? ""
    return p.snapshot.otherNames.includes(name) || p.snapshot.items.some(site => site.id !== id && site.name === name)
  }
  const commit = async () => {
    const edit = editing()
    if (!edit || p.busy) return
    const { id: _id, isTop: _top, legacyReview: _review, ...site } = edit.initial
    if (edit.name.trim() && !duplicate()) site.name = edit.name.trim()
    if (edit.mark !== (site.details?.mark ?? "")) site.details = { ...site.details, mark: edit.mark }
    if (edit.runtime !== runtime(edit.initial)) {
      site.phpBin = edit.runtime === "static" ? null : edit.runtime
      site.phpVersion = 0
    }
    const changed = site.name !== edit.initial.name || site.details !== edit.initial.details
      || edit.runtime !== runtime(edit.initial)
    if (!changed || await p.save(edit.revision, id, site)) editing.set(undefined)
  }
  function Field(q: { name: "name" | "mark" }) {
    return <Input testID={"site-quick-" + q.name + "-" + id} value={editing()?.[q.name] ?? ""}
      class={"h-8 flex-1 min-w-[100px] rounded border px-2 text-sm text-foreground " +
        (q.name === "name" && duplicate() ? "border-destructive" : "border-input")}
      readonly={p.busy} onSubmit={() => void commit()}
      onChange={({ value }) => { if (editing()) editing.set({ ...editing()!, [q.name]: value }) }} />
  }
  return <>
    <View class="min-w-0 flex-1 flex-row items-center" onPress={e => start(e.clickCount)}
    onFocusOut={() => void commit()}>
    <If when={!!editing()} else={<>
      <View class="min-w-0 flex-1 flex-row items-center px-3">
      <View style={{ width: p.row.depth * 16 }} />
      <If when={p.row.branch}>
        <Button testID={"site-tree-" + id} accessibilityLabel={text(p.folded ? "expand" : "collapse")}
          class="size-5 items-center justify-center" onPress={p.toggle}>
          <Text class={font}>{p.folded ? "▸" : "▾"}</Text>
        </Button>
      </If>
      <View class="min-w-0 shrink">
        <If when={!!p.primary && !row().legacyReview} else={<Text class={font + " font-semibold"}>{row().name}</Text>}>
          <If when={!!p.actions && !!p.primary?.enabled} else={
            <Button testID={"site-primary-" + id} accessibilityLabel={href()}
              class="flex-row items-center justify-start" disabled={!p.primary?.enabled} onPress={() => p.primary?.visit()}>
              <Name />
            </Button>
          }>
            <Each of={[href()]} key={url => url}>{url =>
              <UrlQr url={url()} openUrl={() => p.primary?.visit()}
                loadImage={() => p.actions!.load(id, p.snapshot.revision, url())}
                saveImage={() => p.actions!.save(id, p.snapshot.revision, url())}>
                <Name />
              </UrlQr>
            }</Each>
          </If>
        </If>
      </View>
      </View>
      <Text testID={"site-php-" + id} class={"w-[120px] text-center text-sm " + (phpActive() ? "text-green-500" : "text-foreground")} style={{numberOfLines: 1}}>{runtime(row()) === "static" ? "" : phpVersion(row())}</Text>
      <View class="flex-1 min-w-0 px-3">
        <If when={!!row().details?.mark} else={<If when={!row().legacyReview}>
          <Text class="text-sm text-warning opacity-0 group-hover:opacity-100" style={{ numberOfLines: 1 }}>{text("quickHint")}</Text>
        </If>}>
          <HoverCard openDelay={800} placement="top" popupClass="rounded border border-border bg-popover p-3 shadow-md"
            trigger={<View testID={"site-mark-" + id}><Text class={font} style={{numberOfLines: 1}}>{row().details?.mark}</Text></View>}>
            <Text class={font + " select-text"}>{row().details?.mark}</Text>
          </HoverCard>
        </If>
      </View>
    </>}>
      <View class="flex-1 min-w-0 px-3 flex-row"><Field name="name" /></View>
      <View class="w-[120px] px-3">
        <ChoiceField fill id={"site-quick-runtime-" + id} label={text("runtime")}
          items={choices()} value={editing()?.runtime ?? "static"} disabled={p.busy}
          onChange={runtime => {
            if (!editing()) return
            editing.set({ ...editing()!, runtime })
            void commit()
          }} />
      </View>
      <View class="flex-1 min-w-0 px-3 flex-row"><Field name="mark" /></View>
    </If>
  </View>
    <SiteActionMenu id={"site-menu-"+id} label={text("actions")+" "+row().name}
      entries={entries()} editing={!!editing()} deleting={p.deleting} disabled={p.busy} />
    <If when={!!sorting()}>
      <SiteSort prefix="site" label={text("sort")} sticky={text("sticky")}
        top={!!sorting()?.top} index={sorting()?.index ?? 0}
        max={group(!!sorting()?.top).filter(item => item.id !== id).length}
        preview={sortPreview} close={sortEnd} />
    </If>
  </>
}

export function SiteLinks(p: { site: Site; apache: boolean; close(): void; children?: JSX.Element }) {
  const urls = () => {
    const row = p.site
    const names = [row.name, ...row.alias.split(/[\s,;]+/).filter(Boolean)]
    const links: SiteLink[] = []
    for (const tls of [false, true]) {
      const ports = [
        {port: tls ? row.httpsPort : row.httpPort, apache: false},
        {port: tls ? row.apacheHttpsPort : row.apachePort, apache: true},
      ]
      for (const name of names) {
        for (const {port, apache} of ports) {
          if (!port) continue
          const suffix = port === (tls ? 443 : 80) ? "" : ":" + port
          // Link.vue preserves both rows even when the two ports are equal.
          // Apache's low-port restriction applies only to its own Open action.
          links.push({
            url: (tls ? "https://" : "http://") + name + suffix + "/",
            disabled: apache && (!p.apache || port < minWebPort),
          })
        }
      }
    }
    return links
  }
  return <SiteLinkDialog prefix="site" closeId="site-links-close" links={urls()} close={p.close}>
    {p.children}
  </SiteLinkDialog>
}
