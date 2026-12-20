import { colorScheme, effect, Image, signal, Text, View } from "nsh"
import { Button, Input } from "nsh/base"
import compare from "../../../../assets/icons/image-compare.svg"
import trend from "../../../../assets/icons/image-trend.svg"
import { ImageViewer, Tip } from "../../../components/UI"
import folder from "../../../../assets/icons/element-plus/FolderOpened.svg"
import picture from "../../../../assets/icons/element-plus/Picture.svg"
import play from "../../../../assets/icons/element-plus/VideoPlay.svg"
import download from "../../../../assets/icons/element-plus/Download.svg"
import type { ImageInfo, ImagePreview } from "../Wire"
import type { Controller } from "./Controller"
import { tr } from "./Labels"

// The two result surfaces follow BasePreview and CompressPreview. Dark mode uses the theme accent.
const surface = (result: boolean) =>
  colorScheme() === "dark"
    ? undefined
    : {
        backgroundImage: result
          ? "linear-gradient(135deg, #eef2ff 0%, #faf5ff 100%)"
          : "linear-gradient(135deg, #eff6ff 0%, #eef2ff 100%)",
      }
const label = (key: string) => tr("preview." + key)
const kb = (n: number) => (n / 1024).toFixed(2) + " KB"

function Details(p: { info?: ImageInfo; original: boolean; basic: boolean }) {
  return (
    <View
      style={p.original ? undefined : surface(false)}
      class={
        "gap-1.5 rounded-lg border p-3 xl:flex-1 " +
        (p.original
          ? "border-[#e5e7eb] bg-[#f9fafb] dark:border-border dark:bg-muted"
          : "border-[#bfdbfe] dark:border-input bg-accent")
      }
    >
      <View class="mb-0.5 flex-row items-center gap-1">
        <View class={"size-2 rounded-full " + (p.original ? "bg-success" : "bg-primary")} />
        <Text class="flex-1 text-sm font-medium text-foreground">
          {label(p.original ? (p.basic ? "original" : "originalImage") : "compressedImage")}
        </Text>
        <Text
          class={
            "rounded-full px-2 py-1 text-xs font-medium " +
            (p.original
              ? "bg-[#dbeafe] text-[#1d4ed8] dark:bg-accent dark:text-primary"
              : "bg-[#dcfce7] text-[#15803d] dark:bg-success-alert dark:text-success-label")
          }
        >
          {p.info?.format.toUpperCase()}
        </Text>
      </View>
      <View class="flex-row justify-between">
        <Text class="text-xs text-foreground">{label("dimensions")}</Text>
        <Text class="text-xs font-medium text-foreground">
          {p.info?.width} × {p.info?.height}
        </Text>
      </View>
      <View class="flex-row justify-between">
        <Text class="text-xs text-foreground">{label("fileSize")}</Text>
        <Text class="text-xs font-medium text-foreground">{kb(p.info?.size ?? 0)}</Text>
      </View>
    </View>
  )
}

function Metric(p: { name: string; value: string; emphasis?: string }) {
  return (
    <View class="flex-1 items-center gap-1">
      <Text class="text-xs text-[#6b7280] dark:text-muted-foreground">{label(p.name)}</Text>
      <Text class={p.emphasis ? "text-lg font-semibold " + p.emphasis : "text-sm font-medium text-foreground"}>{p.value}</Text>
    </View>
  )
}

function Stats(p: { data?: ImagePreview; basic: boolean }) {
  const before = () => p.data?.original.size ?? 0
  const after = () => p.data?.result.size ?? 0
  const delta = () => before() - after()
  const reduced = () => delta() > 0
  const ratio = () => (reduced() ? "−" : "+") + Number(((Math.abs(delta()) * 100) / (before() || 1)).toFixed(2)) + "%"
  return (
    <>
      <View class="gap-4 xl:flex-row">
        <Details info={p.data?.original} original basic={p.basic} />
        <Details info={p.data?.result} original={false} basic={p.basic} />
      </View>
      <View class="gap-3 rounded-lg border border-[#e0e7ff] dark:border-input bg-accent p-4" style={surface(true)}>
        <View class="flex-row items-center gap-2">
          <Image src={trend} class="size-4 tint-[#6366f1]" />
          <Text class="flex-1 text-sm font-medium text-foreground">{label("compressionResult")}</Text>
          <Text
            class={
              "rounded-full px-2 py-1 text-xs font-medium " +
              (reduced() ? "bg-[#dcfce7] text-[#15803d] dark:bg-success-alert dark:text-success-label" : "bg-card text-destructive")
            }
          >
            {reduced() && p.basic ? "✓ " : ""}
            {label(reduced() ? "effectiveCompression" : "largerAfterCompression")}
          </Text>
        </View>
        <View class="gap-3 xl:flex-row">
          <View class="flex-row gap-3 xl:flex-1">
            <Metric
              name="compressionRatio"
              value={ratio()}
              emphasis={reduced() ? "text-[#16a34a] dark:text-success" : "text-destructive"}
            />
            <Metric name="sizeReduction" value={kb(delta())} emphasis="text-[#2563eb] dark:text-primary" />
          </View>
          <View class="flex-row gap-3 xl:flex-1">
            <Metric name="originalSize" value={kb(before())} />
            <Metric name="compressedSize" value={kb(after())} />
          </View>
        </View>
      </View>
    </>
  )
}

function Legend(p: { before: boolean; onPress(): void }) {
  return (
    <Button class="flex-row items-center gap-2" onPress={p.onPress}>
      <View class={"size-3 rounded-full " + (p.before ? "bg-success" : "bg-primary")} />
      <Text class="text-sm text-foreground">{label(p.before ? "original" : "effect")}</Text>
    </Button>
  )
}

function height(width: number, info?: ImageInfo) {
  return info && info.width ? (width * info.height) / info.width : 1
}

function Compare(p: { data?: ImagePreview; slider: boolean }) {
  const split = signal(50)
  const width = signal(0)
  const enlarged = signal("")
  let anchor = 0
  const info = () => (enlarged() === "before" ? p.data?.original : p.data?.result)
  const cut = () => (width() * split()) / 100
  effect(() => {
    if (p.data?.previewId) split.set(50)
  })
  return (
    <View class="overflow-hidden rounded-lg border border-border bg-muted">
      <If
        when={p.slider}
        else={
          <View class="flex-row">
            <Each of={["before", "after"]} key={(side) => side}>
              {(side) => (
                <View class="min-w-0 flex-1 items-center gap-3 p-3">
                  <Button
                    testID={"image-compress-expand-" + side()}
                    class="w-full"
                    onPress={() => enlarged.set(side())}
                    onLayout={({ bounds }) => width.set(Math.floor(bounds.size.width))}
                  >
                    <Image
                      src={side() === "before" ? p.data?.before : p.data?.after}
                      class="w-full object-contain"
                      style={{ height: height(width(), side() === "before" ? p.data?.original : p.data?.result) }}
                    />
                  </Button>
                  <Legend before={side() === "before"} onPress={() => enlarged.set(side())} />
                </View>
              )}
            </Each>
          </View>
        }
      >
        <View
          class="w-full overflow-hidden"
          onLayout={({ bounds }) => width.set(bounds.size.width)}
          style={{ height: height(width(), p.data?.original) }}
        >
          <Image src={p.data?.after} class="absolute inset-0 h-full w-full object-contain" />
          <View class="absolute bottom-0 left-0 top-0 overflow-hidden" style={{ width: cut() }}>
            <Image src={p.data?.before} class="h-full shrink-0 object-contain" style={{ width: width() }} />
          </View>
          <Button
            testID="image-compress-split-before"
            class="absolute bottom-0 left-0 top-0"
            style={{ width: cut() }}
            accessibilityLabel={label("original")}
            onPress={() => enlarged.set("before")}
          />
          <Button
            testID="image-compress-split-after"
            class="absolute bottom-0 right-0 top-0"
            style={{ left: cut() }}
            accessibilityLabel={label("effect")}
            onPress={() => enlarged.set("after")}
          />
          <View
            testID="image-compress-comparison"
            class="absolute bottom-0 top-0 w-8 items-center justify-center"
            style={{ left: cut() - 16 }}
            accessibilityLabel={label("dragSliderPrompt")}
            onStartShouldSetResponder={() => true}
            onResponderGrant={(e) => {
              anchor = e.pageX - cut()
            }}
            onResponderMove={(e) => split.set(Math.min(100, Math.max(0, ((e.pageX - anchor) * 100) / width())))}
          >
            <View
              class="absolute bottom-0 top-0 w-2"
              style={{ backgroundImage: "linear-gradient(90deg, transparent 0%, #3b82f655 50%, transparent 100%)" }}
            />
            <View
              class="h-12 w-8 items-center justify-center rounded-lg border-2 border-white bg-[#2455dc] shadow-lg"
              style={{ backgroundImage: "linear-gradient(180deg, #2563eb 0%, #1d4ed8 100%)" }}
            >
              <Image src={compare} class="size-4 tint-white" />
            </View>
          </View>
        </View>
        <View class="gap-2 border-t border-border p-3">
          <View class="flex-row justify-between">
            <Legend before onPress={() => enlarged.set("before")} />
            <Legend before={false} onPress={() => enlarged.set("after")} />
          </View>
          <Text class="text-center text-xs text-[#6b7280] dark:text-muted-foreground">{label("dragSliderPrompt")}</Text>
        </View>
      </If>
      <If when={!!enlarged() && !!p.data}>
        <ImageViewer
          src={(enlarged() === "before" ? p.data?.before : p.data?.after) ?? ""}
          width={info()?.width ?? 1}
          height={info()?.height ?? 1}
          onClose={() => enlarged.set("")}
        />
      </If>
    </View>
  )
}

const actionClass = "h-8 w-[46px] items-center justify-center rounded bg-primary hover:opacity-80 disabled:opacity-40"
export function Preview(p: { state: Controller; kind: string; format: string }) {
  const key = () => (p.kind === "compress" ? p.kind + "-" + p.format : p.kind)
  const entry = () => p.state.preview(key())
  const result = () => entry().value
  const compression = () => p.kind === "compress" || p.kind === "basic"
  return (
    <View testID={"image-compress-preview-" + p.kind} class="gap-4 rounded-lg border border-border bg-card p-4">
      <View class="flex-row items-center gap-2">
        <Image src={picture} class="size-5 tint-primary" />
        <Text class="text-sm font-medium text-foreground">
          {label(p.kind === "compress" ? "compressionPreview" : "effectPreview")}
        </Text>
      </View>
      <View class="flex-row items-center gap-3">
        <View class="h-8 min-w-0 flex-1 flex-row overflow-hidden rounded border border-input">
          <Input
            class="min-w-0 flex-1 px-2 text-sm text-foreground"
            value={entry().path}
            readonly
            placeholder={label("selectImageFile")}
          />
          <Button
            class="w-[46px] items-center justify-center border-l border-input bg-muted hover:bg-accent"
            testID={"image-compress-pick-" + p.kind}
            accessibilityLabel={label("selectImageFile")}
            disabled={p.state.picking()}
            onPress={() => void p.state.pickPreview(key(), p.kind, p.format)}
          >
            <Image src={folder} class="size-3.5 tint-muted-foreground" />
          </Button>
        </View>
        <Button
          testID={"image-compress-refresh-" + p.kind}
          class={actionClass}
          accessibilityLabel={tr("refresh")}
          tooltip={<Tip text={tr("refresh")} />}
          disabled={!entry().path || entry().busy}
          onPress={() => void p.state.render(key(), p.kind, p.format, entry().path)}
        >
          <Image src={play} class="size-3.5 tint-primary-foreground" />
        </Button>
        <Button
          testID={"image-compress-save-" + p.kind}
          class={actionClass + " ml-3"}
          accessibilityLabel={tr("save")}
          tooltip={<Tip text={tr("save")} />}
          disabled={!result() || p.state.picking()}
          onPress={() => {
            const value = result()
            if (value) void p.state.exportPreview(value)
          }}
        >
          <Image src={download} class="size-3.5 tint-primary-foreground" />
        </Button>
      </View>
      <If when={!!entry().error}>
        <Text class="text-sm text-destructive">{entry().error}</Text>
      </If>
      <If when={!result()}>
        <Text class="py-10 text-center text-sm text-muted-foreground">
          {tr(entry().busy ? "processing" : compression() ? "preview.selectFileForCompression" : "preview.selectFilePrompt")}
        </Text>
      </If>
      <If when={!!result()}>
        <If when={compression()}>
          <Stats data={result()} basic={p.kind === "basic"} />
        </If>
        <Compare data={result()} slider={p.kind === "compress"} />
      </If>
    </View>
  )
}
