import { TomcatPanel } from "flyenv-native"
import { SiteActionMenu, SiteSort, siteTextColor, siteRow } from "../../components/SiteTable"
import { UrlQr } from "../../components/UI/UrlQr"
import linkIcon from "../../../assets/icons/tomcat-link.svg"
import { cleanup, Image, Clipboard, openUrl, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog, HoverCard, Input, Sheet } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { LogView } from "../../components/Log"
import { Action, font, IconButton } from "../../components/UI"
import { fail, notify } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import type { Catalog, Operations, Site } from "./Wire"

registerMessages("tcRow", {
  links: ["Links", "链接"], sort: ["Sort", "排序"], top: ["Sticky", "置顶"],
  expand: ["Expand subdomains", "展开子域名"], collapse: ["Collapse subdomains", "折叠子域名"],
  action: ["Action", "操作"], site: ["Site", "站点"], open: ["Open", "打开"], copy: ["Copy", "复制"],
})
const label = (key: string) => t("tcRow." + key)
const text = (key: string) => t("tomcatSite." + key)

function siteUrl(row: Site) {
  const ssl = row.useSSL && row.ssl.cert && row.ssl.key
  const port = ssl ? row.port.tomcat_ssl : row.port.tomcat
  return (ssl ? "https://" : "http://") + row.name.trim() + (port === (ssl ? 443 : 80) ? "" : ":" + port)
}

export function SiteRow(p: {
  client: ModuleClient<Installation, Operations>
  depth: number
  branch: boolean
  collapsed: boolean
  toggle(): void
  preview(top: boolean, index: number): void
  endPreview(): void
  site: Site
  catalog: Catalog
  busy: boolean
  edit(): void
  remove(): void
  quick(site: Site): void
  move(isTop: boolean, index: number): void
}) {
  const popup = signal("")
  const quick = signal<Site | undefined>(undefined)
  const top = signal(false)
  const index = signal(0)
  const id = String(p.site.id)
  const links = () => "http://127.0.0.1:" + (p.site.projectPort ?? "undefined") + "/"
  const max = () => p.catalog.items.filter(row => row.id !== p.site.id && row.isTop === top()).length
  const original = () => p.catalog.items.filter(row => row.isTop === p.site.isTop).findIndex(row => row.id === p.site.id)
  const close = () => {
    if (popup() === "sort") {
      if (top() !== p.site.isTop || index() !== original()) p.move(top(), index())
      else p.endPreview()
    }
    popup.set("")
  }
  let blur: ReturnType<typeof setTimeout> | undefined
  const focus = () => clearTimeout(blur)
  cleanup(focus)
  const duplicate = (name: string) => p.catalog.otherNames.includes(name) ||
    p.catalog.items.some(item => item.id !== p.site.id && item.name === name)
  const position = (at: number) => {
    index.set(at)
    p.preview(top(), at)
  }
  const commit = () => {
    const row = quick()
    if (!row) return
    quick.set(undefined)
    const name = row.name.trim()
    row.name = !name || duplicate(name) ? p.site.name : name
    if (row.name !== p.site.name || row.mark !== p.site.mark) p.quick(row)
  }
  function Cell(c: { field: "name" | "mark" }) {
    return <View class="flex-1 min-w-0 justify-center h-9"
      onPress={({ clickCount }) => { if (clickCount === 2 && !p.busy && !quick()) quick.set({ ...p.site }) }}>
      <If when={!!quick()} else={c.field === "name" ?
        <Each of={[siteUrl(p.site)]} key={url => url}>{url =>
          <UrlQr url={url()} openUrl={() => void openUrl(url()).catch(fail)}
            loadImage={() => p.client.specific("siteQr", { id: p.site.id, revision: p.catalog.revision, export: false })}
            saveImage={() => TomcatPanel.saveSiteQr(id, p.catalog.revision, url())}>
            <View class="group flex-row items-center gap-2" style={{ marginLeft: p.depth * 16 + 8 }}>
              <Image src={linkIcon} class="size-[18px] tint-foreground dark:tint-dialog-foreground group-hover:tint-primary" />
              <Text class={siteTextColor + " shrink group-hover:text-primary"} style={{ numberOfLines: 1 }}>{url()}</Text>
            </View>
          </UrlQr>
        }</Each> : <HoverCard openDelay={800} placement="top"
          popupClass="rounded border border-border bg-popover p-3 shadow-md"
          trigger={<View testID={"tc-mark-" + id}><Text class={font} style={{ numberOfLines: 1 }}>{p.site.mark}</Text></View>}>
          <Text class={font + " select-text"}>{p.site.mark}</Text>
        </HoverCard>}>
        <Input testID={"tc-quick-" + c.field + "-" + id} value={quick()?.[c.field] ?? ""}
          class={"h-8 rounded border px-2 text-sm text-foreground " +
            (c.field === "name" && duplicate(quick()?.name ?? "") ? "border-destructive" : "border-input")}
          onChange={({ value }) => quick.set({ ...quick()!, [c.field]: value })} onSubmit={commit} onFocusIn={focus} onFocusOut={() => {
            if (quick()?.[c.field] !== p.site[c.field]) commit()
            else blur = setTimeout(commit, 0)
          }} />
      </If>
    </View>
  }
  function Logs() {
    const kind = "site:" + id + ":" + p.site.name.trim().toLowerCase()
    return <Sheet open side="right" accessibilityLabel={p.site.name} backdropClass="bg-overlay"
      popupClass="bg-card" popupStyle={{ width: windowSize().width * .75 }} onOpenChange={e => { if (!e.open) close() }}>
      <View class="min-h-0 flex-1">
        <View class="flex-row items-center gap-3 p-3">
          <IconButton id="tc-log-close" name="close" label={t("close")} onPress={close} />
          <Text class={font}>{p.site.name}</Text>
        </View>
        <LogView editorId="tc-access-log" label={p.site.name} presentation="drawer" monacoLayout
          read={cursor => p.client.readLog(kind, cursor)} reveal={() => p.client.revealLog(kind)}
          clear={async cursor => {
            if (!cursor) throw new Error(t("tomcat.logChanged"))
            return p.client.clearLog(kind, cursor.id)
          }} fail={fail} />
      </View>
    </Sheet>
  }
  return <View class={siteRow +
    (popup() === "sort" ? "bg-accent" : p.site.isTop ? "bg-muted" : "")}>
    <View class="flex-1 min-w-0 flex-row items-center px-3">
      <If when={p.branch}>
        <Button testID={"tc-tree-" + id} accessibilityLabel={label(p.collapsed ? "expand" : "collapse")}
          class="size-5 items-center justify-center" onPress={p.toggle}>
          <Text class={font}>{p.collapsed ? "▸" : "▾"}</Text>
        </Button>
      </If>
      <Cell field="name" />
    </View>
    <View class="flex-1 flex-row min-w-0 px-3"><Cell field="mark" /></View>
    <SiteActionMenu id={"tc-menu-" + id} label={label("action")+" "+p.site.name} disabled={p.busy} editing={!!quick()}
      entries={[
        {id:"tc-open-"+id, icon:"folder", title:label("open"), run:() => void p.client.specific("revealSite",
          { id: p.site.id, revision: p.catalog.revision }).catch(fail)},
        {id:"tc-edit-"+id, icon:"edit", title:text("edit"), run:p.edit},
        {id:"tc-links-"+id, icon:"link", title:label("links"), run:() => popup.set("links")},
        {id:"tc-log-"+id, icon:"log", title:t("tomcat.log"), run:() => popup.set("log")},
        {id:"tc-sort-"+id, icon:"sort", title:label("sort"), run:() => { top.set(p.site.isTop); index.set(original()); popup.set("sort") }},
        {id:"tc-delete-"+id, icon:"trash", title:text("remove"), run:p.remove},
      ]} />
    <If when={popup() === "log"}><Logs /></If>
    <If when={popup() === "sort"}>
      <SiteSort prefix="tc" label={label("sort")} sticky={label("top")}
        top={top()} index={index()} max={max()} close={close}
        preview={(pinned, at) => { top.set(pinned); position(at) }} />
    </If>
    <If when={popup() === "links"}>
      <Dialog accessibilityLabel={label(popup())} backdropClass="bg-overlay" onOpenChange={e => { if (!e.open) close() }}
        class="m-auto rounded-lg border border-border bg-card p-4 shadow-lg"
        style={{ width: Math.min(600, windowSize().width - 32) }}>
        <View class="gap-3">
          <View class="flex-row items-center">
            <Text class={font + " flex-1"}>{label(popup())}</Text>
            <IconButton name="close" id="tc-popup-close" label={t("close")} onPress={close} />
          </View>
          <If when={popup() === "links"}>
            <View class="flex-row items-center gap-2">
              <Text class={font + " flex-1 select-text"}>{links()}</Text>
              <Action label={label("copy")} onPress={() => void Clipboard.writeText(links()).then(status =>
                notify(status === "failed" ? "clipboardError" : "copied", undefined, status === "failed")).catch(fail)} />
              <Action label={label("open")} onPress={() => void openUrl(links()).catch(fail)} />
            </View>
          </If>
        </View>
      </Dialog>
    </If>
  </View>
}
