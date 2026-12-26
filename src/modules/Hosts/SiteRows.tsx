import { Clipboard, Image, openUrl, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog, HoverCard, Input } from "nsh/base"
import linkIcon from "../../../assets/icons/tomcat-link.svg"
import { UrlQr } from "../../components/UI/UrlQr"
import { Action, ChoiceField, font, IconButton } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { t } from "../../lang"
import type { Installation } from "../../bridge"
import { siteText as text } from "./lang"
import type { Site, SiteDraft, SiteList } from "./Wire"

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
  reveal(id: string, revision: string): Promise<boolean>
}

export function SiteCells(p: {
  actions?: SiteActions
  primary?: { active: boolean; prefix: string; suffix: string; enabled: boolean; visit(): void }
  row: Entry
  snapshot: SiteList
  busy: boolean
  folded: boolean
  toggle(): void
  versions: Installation[]
  lookup(): void
  save(revision: string, id: string, site: SiteDraft): Promise<boolean>
}) {
  const editing = signal<{ revision: string; initial: Site; name: string; mark: string; runtime: string } | undefined>(undefined)
  const row = () => p.row.site
  const id = row().id
  const href = () => p.primary!.prefix + row().name + p.primary!.suffix
  function Name() {
    return <View class="flex-row items-center min-w-0">
      <Image src={linkIcon} class={"size-[18px] mr-2 " + (p.primary?.active ? "tint-primary" : "tint-foreground")} />
      <Text class={font}>{p.primary?.prefix}</Text>
      <Text class={font + " font-semibold shrink"} style={{ numberOfLines: 1 }}>{row().name}</Text>
      <Text class={font}>{p.primary?.suffix}</Text>
    </View>
  }
  function Root() {
    return <Text class="text-xs text-muted-foreground" style={{ numberOfLines: 2 }}>{row().root}</Text>
  }
  const runtime = (site: Site) => site.phpBin || (site.phpVersion ? "legacy-" + site.phpVersion : "static")
  const phpVersion = (site: Site) => site.phpBin
    ? p.versions.find(item => item.bin === site.phpBin)?.version ?? site.details?.phpVersionFull ?? site.phpBin
    : site.phpVersion ? (site.phpVersion / 10).toFixed(1) : text("static")
  const choices = () => [
    { value: "static", title: text("static") },
    ...p.versions.map(item => ({ value: item.bin, title: item.version })),
    ...(runtime(row()) !== "static" && !p.versions.some(item => item.bin === runtime(row()))
      ? [{ value: runtime(row()), title: phpVersion(row()) }] : []),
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
    const { id: _id, legacyReview: _review, ...site } = edit.initial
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
  return <View class="group min-w-[380px] flex-1 flex-row gap-2 items-center" onPress={e => start(e.clickCount)}
    onFocusOut={() => void commit()}>
    <If when={!!editing()} else={<>
      <If when={p.row.branch} else={<View class="size-5" />}>
        <Button testID={"site-tree-" + id} accessibilityLabel={text(p.folded ? "expand" : "collapse")}
          class="size-5 items-center justify-center" onPress={p.toggle}>
          <Text class={font}>{p.folded ? "▸" : "▾"}</Text>
        </Button>
      </If>
      <View class="min-w-0 flex-[2] gap-1" style={{ marginLeft: p.row.depth * 16 }}>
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
        <If when={!!p.actions && !row().legacyReview && !!row().root} else={<Root />}>
          <Button testID={"site-reveal-" + id} accessibilityLabel={text("reveal") + " " + row().root}
            class="items-start" onPress={() => void p.actions!.reveal(id, p.snapshot.revision).catch(fail)}>
            <Root />
          </Button>
        </If>
      </View>
      <Text class={font + " w-[98px] text-center"} style={{numberOfLines: 1}}>{runtime(row()) === "static" ? "" : phpVersion(row())}</Text>
      <View class="flex-1 min-w-0">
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
      <Field name="name" />
      <View class="w-[112px]">
        <ChoiceField fill id={"site-quick-runtime-" + id} label={text("runtime")}
          items={choices()} value={editing()?.runtime ?? "static"} disabled={p.busy}
          onChange={runtime => {
            if (!editing()) return
            editing.set({ ...editing()!, runtime })
            void commit()
          }} />
      </View>
      <Field name="mark" />
    </If>
  </View>
}

export function SiteLinks(p: { site: Site }) {
  const open = signal(false)
  const urls = () => {
    const row = p.site
    const names = [row.name, ...row.alias.split(/[\s,;]+/).filter(Boolean)]
    const links: string[] = []
    for (const tls of [false, true]) {
      const ports = tls ? [row.httpsPort, row.apacheHttpsPort] : [row.httpPort, row.apachePort]
      for (const name of names) {
        for (const port of ports) {
          if (!port) continue
          const suffix = port === (tls ? 443 : 80) ? "" : ":" + port
          links.push((tls ? "https://" : "http://") + name + suffix + "/")
        }
      }
    }
    return links
  }
  const copy = async (url: string) => {
    const result = await Clipboard.writeText(url)
    notify(result === "failed" ? "clipboardError" : "copied", undefined, result === "failed")
  }
  return <>
    <Action id={"site-links-" + p.site.id} label={text("links")} onPress={() => open.set(true)} />
    <If when={open()}>
      <Dialog testID="site-links-dialog" accessibilityLabel={text("links")} backdropClass="bg-overlay"
        onOpenChange={change => open.set(change.open)}
        class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
        style={{ width: Math.min(600, windowSize().width - 36) }}>
        <View class="gap-3">
          <View class="flex-row items-center gap-3">
            <Text class="flex-1 text-base font-semibold text-foreground">{text("links")}</Text>
            <IconButton id="site-links-close" name="close" label={t("close")} onPress={() => open.set(false)} />
          </View>
          <Scroll style={{ maxHeight: Math.max(140, windowSize().height - 200) }}>
            <Each of={urls()}>{(url, index) => <View class="flex-row gap-2 items-center py-1">
              <Text class={font + " flex-1 select-text"}>{url()}</Text>
              <Action id={"site-link-copy-" + index()} label={text("copy")} onPress={() => void copy(url()).catch(fail)} />
              <Action id={"site-link-open-" + index()} label={text("open")} onPress={() => void openUrl(url()).catch(fail)} />
            </View>}</Each>
          </Scroll>
        </View>
      </Dialog>
    </If>
  </>
}
