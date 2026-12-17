import { View, windowSize, type JSX } from "nsh"
import { Segments } from "../UI/index"

export interface ModuleTab {
  id: string
  title: () => string
  page: () => JSX.Element
  keepMounted?: boolean
}
export default function ModulePage(p: {
  id: string
  tabs: ModuleTab[]
  selected: string
  onChange: (id: string) => void
  joined?: boolean
}) {
  const visible = () => p.tabs.filter((tab) => tab.id === p.selected || tab.keepMounted)
  return (
    <>
      <View
        desktop={{ windowDrag: true }}
        style={{ paddingLeft: windowSize().width <= 960 ? 20 : 0 }}
      >
        <Segments
          id={p.id}
          joined={p.joined}
          onCard={p.joined}
          value={p.selected}
          items={p.tabs.map((tab) => ({ value: tab.id, title: tab.title() }))}
          onChange={p.onChange}
        />
      </View>
      <Each of={visible()} key={(tab) => tab.id}>
        {(entry) => {
          const Page = entry().page
          if (!entry().keepMounted) return <Page />
          return <View class="flex-1 min-h-0" style={{ display: entry().id === p.selected ? "flex" : "none" }}>
            <Page />
          </View>
        }}
      </Each>
    </>
  )
}
