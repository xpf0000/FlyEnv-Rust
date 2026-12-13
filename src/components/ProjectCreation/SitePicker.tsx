import { signal, Text, View, windowSize, type Signal, type JSX } from "nsh"
import { Button, Dialog } from "nsh/base"
import { Close, frame, label, layout } from "./Dialog"

export interface TemplatePage {
  module: string
  name: string
  Cards(p: { dialog?: boolean }): JSX.Element
  Dialogs(): JSX.Element
  busy(): boolean
}

export function sitePicker(entries: TemplatePage[], visible: Signal<boolean>) {
  const current = signal(entries[0].module)
  const close = () => visible.set(false)
  const active = () => entries.filter(entry => entry.module === current())
  return () => <>
    <If when={visible()}>
      <Dialog testID="site-new-project" accessibilityLabel={label("title")} closeOnBackdropPress={false}
        class={frame} backdropClass="bg-black/50" onOpenChange={({open}) => { if (!open) close() }}
        style={{ ...layout(), height: Math.min(582, windowSize().height * 0.85 - 8) }}>
        <View class="h-[45px] flex-row justify-between">
          <Text class="text-base text-foreground">{label("title")}</Text>
          <View class="h-6 flex-row rounded overflow-hidden border border-border">
            <Each of={entries} key={entry => entry.module}>{entry => (
              <Button testID={"site-create-tab-" + entry().module} accessibilityLabel={entry().name}
                class={"px-[11px] justify-center border-r border-border " +
                  (current() === entry().module ? "bg-primary" : "bg-dialog hover:bg-accent")}
                onPress={() => current.set(entry().module)}>
                <Text class={"text-xs " + (current() === entry().module ? "text-primary-foreground" : "text-foreground")}>
                  {entry().name}
                </Text>
              </Button>
            )}</Each>
          </View>
          <Close id="site-create-close" dismiss={close} />
        </View>
        <View class="flex-1 min-h-0 mx-2.5 mb-[5px]">
          <Each of={active()} key={entry => entry.module}>{entry => {
            const Cards = entry().Cards
            return <Cards dialog />
          }}</Each>
        </View>
      </Dialog>
      <Each of={active()} key={entry => entry.module}>{entry => {
        const Dialogs = entry().Dialogs
        return <Dialogs />
      }}</Each>
    </If>
  </>
}
