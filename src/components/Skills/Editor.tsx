import { Image, keymap, Scroll, Text, View, windowSize } from "nsh"
import { Button, Editor, ResizablePanel, ResizablePanelGroup, Sheet, TextView } from "nsh/base"
import { editorLook } from "../UI"
import { icon } from "../UI/icons"
import { registerMessages, t } from "../../lang"
import { editorFamily, editorSize } from "../../store/Editor"
import code from "../../../assets/icons/markdown-left.svg"
import both from "../../../assets/icons/markdown-center.svg"
import preview from "../../../assets/icons/element-plus/Picture.svg"

const button = "group rounded items-center justify-center hover:bg-muted active:opacity-70 focus-visible:outline"
const tools = { code, both, preview }
const modes = ["code", "both", "preview"] as const

registerMessages("skillEditor", {
  preview: ["Preview", "预览"],
  code: ["Code", "源码"],
  both: ["Code and preview", "源码和预览"],
  resize: ["Resize panels", "调整分栏宽度"],
})

type Field<T> = { (): T; set(value: T): void }
type EditorModel = {
  text: Field<string>
  mode: Field<"code" | "both" | "preview">
  saving(): boolean
  reading(): boolean
  writable(): boolean
  dirty(): boolean
  close(): void
  save(): unknown
}

export function SkillEditor(p: { model: EditorModel; title: string }) {
  const model = p.model
  const title = () => p.title
  keymap.bind("mod+s", () => void model.save())
  return <Sheet open side="right" accessibilityLabel={title()} closeOnBackdropPress={false}
    closeOnEscape={!model.saving()} closeOnSwipe={false} backdropClass="bg-overlay"
    popupClass="bg-card" popupStyle={{ width: windowSize().width * .8 }}
    onOpenChange={event => { if (!event.open) model.close() }}>
    <View class="flex-1 min-h-0 overflow-hidden">
      <View class="flex-row items-center px-3 pr-5 h-[55px] overflow-hidden gap-3">
        <Button testID="ai-skill-close" class={button + " size-6"} disabled={model.saving()}
          accessibilityLabel={t("close")} onPress={model.close}>
          <Image src={icon("delete")} class="size-[18px] tint-foreground group-hover:tint-primary" />
        </Button>
        <Text class="flex-1 min-w-0 truncate text-sm text-foreground">{title()}</Text>
        <View class="shrink-0 flex-row items-center gap-2">
          {modes.map(mode => <Button testID={"ai-skill-" + mode} accessibilityLabel={t("skillEditor." + mode)}
            class={button + " size-7" + (mode === model.mode() ? " bg-gray-300" : " hover:bg-gray-200")}
            accessibilityState={{ selected: mode === model.mode() }} onPress={() => model.mode.set(mode)}>
            <Image src={tools[mode]} class={"tint-foreground group-hover:tint-primary " +
              (mode === "both" ? "size-6" : mode === "code" ? "size-[18px]" : "size-[19px] dark:tint-foreground")} />
          </Button>)}
          <Button testID="ai-skill-save" class={button + " size-7 ml-3"} accessibilityLabel={t("save")}
            disabled={!model.dirty() || model.saving()} onPress={() => void model.save()}>
            <Image src={icon("Save")} class={"size-[19px] dark:tint-foreground" + (model.writable() ? "" : " opacity-50")} />
            <If when={model.dirty()}><View class="absolute right-0 top-0 size-2 rounded-full bg-destructive" /></If>
          </Button>
        </View>
      </View>
      <View class="flex-1 min-h-0 overflow-hidden">
        <If when={!model.reading()} else={<Text class="p-5 text-sm text-muted-foreground">{t("loading")}</Text>}>
          <ResizablePanelGroup axis="horizontal" handleClass="w-[5px] bg-border"
            handleAccessibilityLabel={t("skillEditor.resize")}>
            <ResizablePanel visible={model.mode() !== "preview"} minSize={84} class="overflow-hidden">
              <Editor testID="ai-skill-editor" {...editorLook} language="markdown" lineNumbers softWrap
                fontFamily={editorFamily()} fontSize={editorSize().fontSize} lineHeight={editorSize().lineHeight}
                accessibilityLabel={title()} value={model.text()} readOnly={!model.writable()}
                onChange={event => { if (model.writable()) model.text.set(event.value) }} />
            </ResizablePanel>
            <ResizablePanel visible={model.mode() !== "code"} minSize={84} class="overflow-hidden rounded-md bg-card">
              <Scroll class="flex-1 min-h-0 p-5">
                <TextView testID="ai-skill-markdown" class="text-foreground" markdown={model.text()} selectable
                  options={{ html: false, images: false }} links="report" />
              </Scroll>
            </ResizablePanel>
          </ResizablePanelGroup>
        </If>
      </View>
    </View>
  </Sheet>
}
