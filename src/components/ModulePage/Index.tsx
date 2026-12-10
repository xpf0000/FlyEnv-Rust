import { View, windowSize, type JSX } from "nsh"
import { Segments } from "../UI/index"

export interface ModuleTab {
  id: string
  title: () => string
  page: () => JSX.Element
}
export default function ModulePage(p: {
  id: string
  tabs: ModuleTab[]
  selected: string
  onChange: (id: string) => void
}) {
  const visible = () => p.tabs.filter((tab) => tab.id === p.selected)
  return (
    <>
      <View
        desktop={{ windowDrag: true }}
        style={{ paddingLeft: windowSize().width <= 960 ? 20 : 0 }}
      >
        <Segments
          id={p.id}
          value={p.selected}
          items={p.tabs.map((tab) => ({ value: tab.id, title: tab.title() }))}
          onChange={p.onChange}
        />
      </View>
      <Each of={visible()} key={(tab) => tab.id}>
        {(entry) => {
          const Page = entry().page
          return <Page />
        }}
      </Each>
    </>
  )
}
