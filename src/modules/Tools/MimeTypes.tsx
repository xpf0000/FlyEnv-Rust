import { Scroll, signal, Text, View } from "nsh"
import { DataTable, Select } from "nsh/base"
import webIcon from "../../../assets/icons/tools/reference-web.svg"
import { outline } from "../../components/UI"
import { t } from "../../lang"
import { queryTool, type ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import type { MimeCatalog } from "./Wire"

const emptyCatalog: MimeCatalog = { extensions: [], types: [] }
const columns = [
  { key: "mimeType", title: "MIME Types", width: 180, grow: 1 },
  { key: "extensions", title: "Extensions", width: 180, grow: 1 },
]

function MimeSelect(p: {
  id: string; label: string; placeholder: string; value: string | null
  items: { title: string; value: string }[]; change(value: string | null): void
}) {
  return <Select testID={p.id} searchTestID={p.id + "-search"} searchable cover={false}
    accessibilityLabel={p.label} searchAccessibilityLabel={p.label}
    placeholder={p.placeholder} searchPlaceholder={p.placeholder}
    value={p.value} items={p.items} onChange={({ value }) => p.change(value)}
    class="my-4 h-8 rounded border border-input bg-background px-3"
    popupClass="rounded border border-input bg-dialog py-1 shadow-md"
    searchClass="h-8 border-b border-input px-3 text-sm text-foreground"
    itemClass="min-h-8 justify-center px-3 text-sm text-dialog-foreground focus:bg-dropdown-focus selected:text-primary"
    trigger={() => <View class="min-w-0 flex-1 flex-row items-center justify-between gap-2">
      <Text style={{ numberOfLines: 1 }} class={"min-w-0 flex-1 text-sm " + (p.value ? "text-foreground" : "text-muted-foreground")}>
        {p.items.find(item => item.value === p.value)?.title ?? p.placeholder}
      </Text>
      <Text class="text-muted-foreground">⌄</Text>
    </View>} empty={<Text class="px-3 py-2 text-sm text-muted-foreground">{t("noData")}</Text>} />
}

function Badge(p: { text: string; primary?: boolean }) {
  return <View selectable class={"min-h-6 justify-center rounded-full px-2 " + (p.primary ? "bg-primary" : "bg-muted-foreground")}>
    <Text class="text-xs text-white">{p.text}</Text>
  </View>
}

export function createMimeTypesTool(client: ToolClient) {
  function MimeTypes() {
    const catalog = signal(emptyCatalog)
    const mime = signal<string | null>(null)
    const extension = signal<string | null>(null)
    const extensionsFound = () => catalog().extensions.find(row => row.mimeType === mime())?.extensions ?? []
    const mimeFound = () => catalog().types.find(row => row.extension === extension())?.mimeType ?? ""
    queryTool(() => () => client.specific("mimeCatalog", {}), value => catalog.set(value ?? emptyCatalog))

    return <Scroll testID="tools-mime-types-page" class="min-h-0 flex-1">
      <View class="p-3 pb-0">
        <View class={outline + " p-5"}>
          <Text class="text-2xl font-bold text-foreground">MIME Type to Extension</Text>
          <Text class="mt-1 text-sm text-foreground opacity-80">Know which file extensions are associated to a MIME type</Text>
          <MimeSelect id="mime-type-select" label="MIME Type to Extension"
            placeholder="Select your MIME type here... (ex: application/pdf)" value={mime()}
            items={catalog().extensions.map(row => ({ title: row.mimeType, value: row.mimeType }))} change={mime.set} />
          <If when={extensionsFound().length > 0}>
            <View class="flex-row flex-wrap items-center gap-1">
              <Text class="text-sm text-foreground">Extensions of files with the</Text>
              <Badge text={mime() ?? ""} />
              <Text class="text-sm text-foreground">MIME type:</Text>
            </View>
            <View testID="mime-extension-result" class="mt-2.5 flex-row flex-wrap gap-2.5">
              <Each of={extensionsFound()} key={value => value}>{value => <Badge text={"." + value()} primary />}</Each>
            </View>
          </If>
        </View>
        <View class={outline + " my-4 p-5"}>
          <Text class="text-2xl font-bold text-foreground">File extension to MIME type</Text>
          <Text class="mt-1 text-sm text-foreground opacity-80">Know which MIME type is associated with a file extension</Text>
          <MimeSelect id="mime-extension-select" label="File extension to MIME type"
            placeholder="Select your mimetype here... (ex: application/pdf)" value={extension()}
            items={catalog().types.map(row => ({ title: "." + row.extension, value: row.extension }))} change={extension.set} />
          <If when={!!extension()}>
            <View class="flex-row flex-wrap items-center gap-1">
              <Text class="text-sm text-foreground">MIME type associated to the extension</Text>
              <Badge text={extension() ?? ""} />
              <Text class="text-sm text-foreground">file extension:</Text>
            </View>
            <View testID="mime-type-result" class="mt-2.5 flex-row"><Badge text={mimeFound()} primary /></View>
          </If>
        </View>
        <DataTable testID="mime-catalog-table" accessibilityLabel={tr("mimeTypesTitle")} columns={columns}
          data={catalog().extensions} rowSelectable={false} columnSelectable={false}
          resizableColumns={false} movableColumns={false} rowHeight={42} headerHeight={40}
          class="h-[420px]" classes={{ header: "border-b border-border", headerCell: "px-3 text-sm text-muted-foreground", row: "border-b border-border" }}
          renderCell={cell => cell.key === "mimeType"
            ? <View selectable><Text class="px-3 text-sm text-foreground">{cell.text}</Text></View>
            : <View class="flex-row flex-wrap content-center gap-x-2.5 px-3">
              <Each of={catalog().extensions[cell.row]?.extensions ?? []} key={value => value}>
                {value => <Badge text={"." + value()} />}
              </Each>
            </View>}
          empty={<Text class="p-5 text-center text-sm text-muted-foreground">{t("noData")}</Text>} />
      </View>
    </Scroll>
  }

  return { id: "mime-types", icon: webIcon, category: "web", label: () => tr("mimeTypesTitle"), page: MimeTypes }
}
