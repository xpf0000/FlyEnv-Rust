import { computed, Image, Scroll, signal, Text, View } from "nsh"
import { Accordion, AccordionHeader, AccordionItem, AccordionPanel, AccordionTrigger, Button, Combobox } from "nsh/base"
import { button, Glyph, Tip } from "../UI"
import { icon } from "../UI/icons"
import { registerMessages, t } from "../../lang"

registerMessages("templateGallery", {
  search: ["Search", "Search"],
  visit: ["Open {name} website", "打开 {name} 网站"],
})

export type Catalog = Record<string, { url: string; confirmInstall?: string }>

// Shared by each module tab and the site dialog. Popup focus is view-local.
export class GalleryState {
  readonly query = signal("")
  readonly names
  readonly initials
  readonly expanded
  readonly prefix
  constructor(module: string, readonly catalog: Catalog) {
    this.prefix = module + "-create-"
    this.names = Object.keys(catalog)
    this.initials = [...new Set(this.names.map(name => name[0].toUpperCase()))].sort()
    this.expanded = signal(this.initials)
  }
}

function matches(names: string[], query: string) {
  const text = query.toLowerCase()
  return names.filter(name => {
    const key = name.toLowerCase()
    return key.includes(text) || text.includes(key)
  })
}

function groups(initials: string[], matched: string[]) {
  return initials.flatMap(letter => {
    const sorted = matched.filter(name => name.toUpperCase().startsWith(letter)).sort()
    const rows: string[][] = []
    for (let i = 0; i < sorted.length; i += 2) rows.push(sorted.slice(i, i + 2))
    return rows.length ? [{ letter, rows }] : []
  })
}

function Search(p: { state: GalleryState; matched: string[]; dialog?: boolean }) {
  const open = signal(false)
  // Native Combobox also filters by title. Include the reverse match (e.g.
  // "laravel 12") in that filter while drawing the original name in every row.
  const options = computed(() => p.matched.map(value => ({
    value, title: value.toLowerCase().includes(p.state.query().toLowerCase()) ? value : p.state.query(),
  })))
  const fill = (text: string) => {
    p.state.query.set(text)
    open.set(false)
  }
  return (
    <Combobox testID={p.state.prefix + "search-box"} inputTestID={p.state.prefix + "search"}
      accessibilityLabel={t("search")} placeholder={t("templateGallery.search")}
      class={"group h-8 shrink-0 flex-row items-center rounded border border-input px-2.5 hover:border-disabled focus-within:border-primary" + (p.dialog ? " bg-dialog" : "")}
      inputClass="flex-1 min-w-0 text-sm text-dialog-foreground placeholder:text-disabled"
      items={options()} open={open() && !!p.state.query() && !!p.matched.length}
      multiple query={p.state.query()} value={p.state.query() ? [p.state.query()] : []}
      onQueryChange={({ query }) => { p.state.query.set(query); open.set(!!query) }}
      onOpenChange={({ open: next }) => { if (!next) open.set(false) }}
      onChange={({ value }) => fill(value[value.length - 1] ?? p.state.query())}
      offset={36} popupClass="rounded border border-border bg-popover dark:bg-editor py-2.5 shadow-md"
      listClass="max-h-[280px]" itemClass="h-[34px] justify-center px-5 hover:bg-accent focus:bg-accent"
      renderItem={item => <Text testID={p.state.prefix + "suggestion-" + item.value}
        class="text-sm text-dialog-foreground">{item.value}</Text>}
      suffix={
        <View class="flex-row items-center gap-2">
          <If when={!!p.state.query()}>
            <Button testID={p.state.prefix + "clear"} accessibilityLabel={t("clear")} onPress={() => fill("")}
              class={button + " size-4 opacity-0 group-hover:opacity-100 focus-visible:opacity-100 transition-opacity"}>
              <Image src={icon("close")} class="size-3 tint-disabled" />
            </Button>
          </If>
          <View class="size-4 justify-center items-center">
            <View class="size-[13px] border border-disabled rounded-full" />
            <View class="absolute bottom-0.5 right-0 w-1 h-px bg-disabled rotate-45" />
          </View>
        </View>
      }
    />
  )
}

interface GalleryProps {
  dialog?: boolean
  state: GalleryState
  choose(name: string): void
  visit(url: string): void
}

function FrameworkCard(p: { state: GalleryState; name: string; choose(name: string): void; visit(url: string): void }) {
  const visitLabel = () => t("templateGallery.visit", { name: p.name })
  return (
    <View class="group/template relative flex-1 min-w-0 h-[104px] rounded-md bg-project-template hover:shadow-lg">
      <Button testID={p.state.prefix + "card-" + p.name} accessibilityLabel={p.name}
        onPress={() => p.choose(p.name)}
        class="flex-1 rounded-md p-3 justify-center items-center active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
        <Text class="text-xl text-foreground" style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>{p.name}</Text>
      </Button>
      <Button testID={p.state.prefix + "link-" + p.name} accessibilityLabel={visitLabel()}
        tooltip={<Tip text={visitLabel()} />} onPress={() => p.visit(p.state.catalog[p.name].url)}
        class={button + " absolute right-2 bottom-2 size-5 opacity-0 group-hover/template:opacity-100 focus-visible:opacity-100 transition-opacity"}>
        <Glyph name="http" size={20} />
      </Button>
    </View>
  )
}

export function Gallery(p: GalleryProps) {
  const matched = computed(() => matches(p.state.names, p.state.query()))
  const sections = computed(() => groups(p.state.initials, matched()))
  return (
    <View class="flex-1 min-h-0 min-w-0 gap-12">
      <Search state={p.state} matched={matched()} dialog={p.dialog} />
      <Scroll testID={p.state.prefix + "scroll"} class="flex-1 min-h-0">
        <Accordion multiple value={p.state.expanded()} onChange={({ value }) => p.state.expanded.set(value)}
          class={"border-y border-border/50" + (p.dialog ? " bg-dialog" : "")}>
          <Each of={sections()} key={section => section.letter}>
            {(section, index) => (
              <AccordionItem value={section().letter} class={index() ? "border-t border-border/50" : ""}>
                <AccordionHeader>
                  <AccordionTrigger testID={p.state.prefix + "group-" + section().letter}
                    accessibilityLabel={section().letter}
                    class="group h-[49px] flex-row items-center justify-between pr-[11px] hover:bg-muted active:opacity-70 focus-visible:ring-2 focus-visible:ring-ring">
                    <Text class="text-[13px] font-medium text-foreground">{section().letter}</Text>
                    <View class="size-[7px] border-t border-r border-foreground rotate-45 group-aria-expanded:rotate-[135deg] transition-transform" />
                  </AccordionTrigger>
                </AccordionHeader>
                <AccordionPanel reveal accessibilityLabel={section().letter}>
                  <View class="px-2 pt-2 pb-[33px] gap-4">
                    <Each of={section().rows} key={pair => pair[0]}>
                      {pair => (
                        <View class="flex-row gap-4">
                          <Each of={pair()} key={name => name}>
                            {name => <FrameworkCard state={p.state} name={name()} choose={p.choose} visit={p.visit} />}
                          </Each>
                          <If when={pair().length === 1}><View class="flex-1" /></If>
                        </View>
                      )}
                    </Each>
                  </View>
                </AccordionPanel>
              </AccordionItem>
            )}
          </Each>
        </Accordion>
      </Scroll>
    </View>
  )
}
