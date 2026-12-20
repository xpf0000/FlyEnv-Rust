import { computed, effect, Image, Scroll, signal, Text, View, windowSize, type JSX } from "nsh"
import { Button, Input } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import icon from "../../../assets/icons/tools/base64-file.svg"
import upload from "../../../assets/icons/tools/base64-upload.svg"
import { backendError } from "../../bridge"
import { button, font, outline } from "../../components/UI"
import { fail } from "../../core/Notification"
import { canonicalPayload, droppedPath, fileReader } from "./Base64File"
import { copyValue } from "./Client"
import { toolText as tr } from "./lang"

const area = "h-[115px] w-full shrink-0 rounded border bg-card px-[11px] py-[5px] text-sm text-foreground focus:border-primary "
const action = button + " " + outline + " h-8 px-[15px]"

function Page() {
  const input = signal("")
  const payload = computed(() => canonicalPayload(input()))
  const output = signal("")
  const preview = signal("")
  const previewWidth = signal(0)
  const naturalSize = signal({ width: 1, height: 1 })
  const imageSize = computed(() => {
    const { width, height } = naturalSize()
    const fitted = Math.min(width, previewWidth() || 1)
    return { width: fitted, height: fitted * height / width }
  })
  const dialog = signal(false)
  const dragging = signal(false)
  const reader = fileReader(path => FlyEnv.importBase64File(path), value => output.set(value), error => fail(backendError(error)))
  effect(() => () => reader.dispose())

  async function choose() {
    if (dialog()) return
    dialog.set(true)
    try { await reader.load() } finally { dialog.set(false) }
  }

  async function save() {
    const data = payload()
    if (data === null || dialog()) return
    dialog.set(true)
    try { await FlyEnv.exportBase64File(data) }
    catch (error) {
      const reason = backendError(error)
      fail(reason, reason.code === "reveal" ? "tools.revealFailed" : "operationFailed")
    } finally { dialog.set(false) }
  }

  function showImage() {
    if (preview()) return
    naturalSize.set({ width: 1, height: 1 })
    preview.set(/^data:image\/[^,]+;base64,/i.test(input()) ? input() : "invalid")
  }

  const card = (id: string, title: string, body: JSX.Element) =>
    <View testID={"b64-" + id} class="min-w-0 shrink-0 rounded border border-border bg-card shadow-md xl:flex-1">
      <View class="h-[58px] justify-center border-b border-border px-5">
        <Text class="text-base text-foreground">{title}</Text>
      </View>
      <View class="p-5">{body}</View>
    </View>

  return <Scroll testID="b64-scroll" class="min-h-0 flex-1">
    <View class={"w-full min-w-0 gap-3 " + (windowSize().width >= 1280 ? "flex-row items-start" : "flex-col")}>
      {card("decode", "Base64 to file", <>
        <Input testID="b64-input" accessibilityLabel="Base64 to file" multiline autoCorrect={false}
          autoCapitalize="none" placeholder="Put your base64 file string here..." value={input()}
          class={area + (payload() === null ? "border-destructive" : "border-input")}
          onChange={({ value }) => { input.set(value); preview.set("") }} />
        <View class="h-[18px] justify-center">
          <If when={payload() === null}><Text class="text-xs text-destructive">Invalid base 64 string</Text></If>
        </View>
        <If when={!!preview()}>
          <View class="mb-4 items-center" onLayout={({ bounds }) => previewWidth.set(bounds.size.width)}>
            <If when={preview() === "invalid"} else={<Image testID="b64-image" src={preview()}
              class="object-contain" style={imageSize()}
              onLoad={({ size }) => naturalSize.set(size)} onError={() => preview.set("invalid")} />}>
              <Text class={font + " leading-[21px]"}>Invalid base 64 string image</Text>
            </If>
          </View>
        </If>
        <View class="flex-row justify-center gap-6">
          <Button testID="b64-preview" class={action} onPress={showImage}><Text class={font}>Preview image</Text></Button>
          <Button testID="b64-save" class={action} disabled={dialog() || payload() === null} onPress={save}>
            <Text class={font}>Save file</Text>
          </Button>
        </View>
      </>)}
      {card("encode", "File to base64", <>
        <View testID="b64-drop" onFileDragEnter={() => dragging.set(true)} onFileDragLeave={() => dragging.set(false)}
          onFileDrop={({ uris }) => {
            dragging.set(false)
            const path = droppedPath(uris)
            if (path && !dialog()) void reader.load(path)
          }}>
          <Button testID="b64-open" class={button + " mb-4 h-[149px] gap-3 border-2 border-dashed " +
            (dragging() ? "border-primary bg-accent" : "border-border dark:border-foreground")} disabled={dialog()} onPress={choose}>
            <Image class="size-12 object-contain tint-foreground" src={upload} />
            <Text class={font}>{tr("fileDrop")}</Text>
          </Button>
        </View>
        <Input testID="b64-output" accessibilityLabel="File to base64" multiline readonly value={output()}
          placeholder="File in base64 will be here" class={area + "border-input"} />
        <View class="mt-4 flex-row justify-center">
          <Button testID="b64-copy" class={action} onPress={() => copyValue(output(), "success")}>
            <Text class={font}>Copy</Text>
          </Button>
        </View>
      </>)}
    </View>
  </Scroll>
}

export const base64FileTool = { id: "base64-file-converter", category: "converter", icon,
  label: () => tr("base64File"), page: () => <Page /> }
