import { View, windowSize, type JSX } from "nsh"
import { CardAppearance, RaisedCard, raisedAppearance } from "../UI/ModuleCard"
import { Segments } from "../UI/index"

export interface ModuleTab {
  id: string
  title: () => string
  page: () => JSX.Element
  keepMounted?: boolean
  clipShadow?: boolean
}
export default function ModulePage(p: {
  id: string
  tabs: ModuleTab[]
  selected: string
  onChange: (id: string) => void
  joined?: boolean
  elevated?: boolean
}) {
  const visible = () => p.tabs.filter((tab) => tab.id === p.selected || tab.keepMounted)
  const Contents = () => (
    <>
      <View
        desktop={{ windowDrag: true }}
        style={{ paddingLeft: windowSize().width <= 960 ? 20 : 0 }}
      >
        <Segments
          id={p.id}
          joined={p.joined}
          elevated={p.elevated}
          onCard={p.joined}
          value={p.selected}
          items={p.tabs.map((tab) => ({ value: tab.id, title: tab.title() }))}
          onChange={p.onChange}
        />
      </View>
      <Each of={visible()} key={(tab) => tab.id}>
        {(entry) => {
          const Page = entry().page
          if (p.elevated) {
            // .main-block clips the shadow to its 20pt vertical and 8pt
            // trailing padding. Main has already supplied those insets.
            // Some pages also clip directly at the card bounds.
            return <View class={"flex-1 min-h-0 min-w-0 overflow-hidden" +
              (entry().clipShadow ? "" : " -my-5 -mr-2 py-5 pr-2")}
              style={{ display: entry().id === p.selected ? "flex" : "none" }}>
              <RaisedCard><Page /></RaisedCard>
            </View>
          }
          if (!entry().keepMounted) return <Page />
          return <View class="flex-1 min-h-0" style={{ display: entry().id === p.selected ? "flex" : "none" }}>
            <Page />
          </View>
        }}
      </Each>
    </>
  )
  return p.elevated
    ? <CardAppearance.Provider value={raisedAppearance}><Contents /></CardAppearance.Provider>
    : <Contents />
}
