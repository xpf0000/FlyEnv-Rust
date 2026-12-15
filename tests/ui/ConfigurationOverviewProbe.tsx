import { mount, signal, Text, View } from "nsh"
import { Button, Editor, type EditorFoldRange, type EditorRef } from "nsh/base"
import { Window } from "nsh/desktop"
import { ConfigurationOverview, type OverviewScroll } from "../../src/components/Conf/Overview"

function Probe() {
  const lines = Array.from({ length: 720 }, (_, index) => "fixture_" + (index + 1) + "=" + "x".repeat(260))
  const scroll = signal<OverviewScroll>({ offset: { x: 0, y: 0 }, size: { width: 0, height: 0 },
    contentSize: { width: 0, height: 0 } })
  const editorWidth = signal(0)
  const firstVisible = signal(0)
  const folds = signal<EditorFoldRange[]>([])
  let editor!: EditorRef
  let epoch = 0
  return <View class="flex-1 flex-row" onLayout={({ bounds }) => editorWidth.set(bounds.size.width)}>
    <Editor ref={ref => { editor = ref }} testID="config-editor" class="flex-1" value={lines.join("\n")}
      softWrap={false} lineHeight={32} fontSize={16} scrollBeyondLastLine={false}
      onFoldChange={({ folds: ranges }) => folds.set(ranges)}
      onScroll={async value => {
        const current = ++epoch
        scroll.set(value)
        const range = await editor?.visibleRange()
        if (range && current === epoch) firstVisible.set(range.start.line)
      }} />
    <ConfigurationOverview lines={lines} folds={folds()} firstVisible={firstVisible()}
      scroll={scroll()} editorWidth={editorWidth()} lineHeight={32} fontSize={16}
      scrollTo={y => editor?.setScrollOffset({ x: scroll().offset.x, y })} />
    <Button testID="overview-probe-fold" class="absolute top-0 right-[150px] bg-card"
      onPress={() => {
        editor.setFolds([{ startLine: 19, endLine: 229 }])
        editor.setScrollOffset({ x: 144, y: 0 })
      }}><Text>{"Fixture horizontal " + Math.round(scroll().offset.x) + " folds " + folds().length}</Text></Button>
  </View>
}
mount(() => <Window id="main">{Probe}</Window>)
