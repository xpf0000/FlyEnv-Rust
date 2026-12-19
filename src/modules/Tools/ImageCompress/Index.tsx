import { effect, Image, Scroll, signal, Text, View } from "nsh"
import { Button, Input, Slider, Tab, Tabs } from "nsh/base"
import { Action, Check, Toggle, Tip } from "../../../components/UI"
import icon from "../../../../assets/icons/tools/image-compress.svg"
import type { ToolClient } from "../Client"
import type { ImageItem } from "../Wire"
import { createImageController, type Controller } from "./Controller"
import { Basic, codecs, CommonCompression, Compression, Effects, Heading, Texture, Watermark } from "./Config"
import { tr } from "./Labels"

const tabs = [
  ["batch", "batchProcessing"], ["basic", "basicConfig"], ["compress", "compressConfig"],
  ["effects", "effectsConfig"], ["watermark", "watermarkConfig"], ["texture", "textureConfig"],
] as const

function size(bytes: number) {
  const unit = bytes >= 1048576 ? 1048576 : bytes >= 1024 ? 1024 : 1
  return (unit === 1 ? bytes : (bytes / unit).toFixed(2)) + (unit === 1 ? " B" : unit === 1024 ? " KB" : " MB")
}

function Meta(p: { item: ImageItem | undefined; pending?: boolean }) {
  const info = () => p.item?.info
  return <View class="w-24 shrink-0 items-start gap-1 sm:w-[140px]">
    <If when={!!p.item?.error}>
      <Text class="text-xs text-destructive">{p.item?.error}</Text>
    </If>
    <If when={!!info()}>
      <Text class="rounded border border-input px-2 text-xs text-primary">{info()?.format}</Text>
      <Text class="rounded border border-input px-2 text-xs text-success">{info()?.width}x{info()?.height}</Text>
      <Text class="rounded border border-input px-2 text-xs text-foreground">{size(info()?.size ?? 0)}</Text>
    </If>
    <If when={!!p.pending}><Text class="text-xs text-muted-foreground">{tr("processing")}</Text></If>
  </View>
}

const small = "size-8 shrink-0 items-center justify-center rounded hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-35"

function Icon(p: { id: string; text: string; label: string; disabled?: boolean; onPress(): void }) {
  return <Button testID={"image-compress-" + p.id} class={small} disabled={p.disabled} onPress={p.onPress}
    accessibilityLabel={p.label} tooltip={<Tip text={p.label} />}>
    <Text class="text-lg text-primary">{p.text}</Text>
  </Button>
}

function Batch(p: { state: Controller }) {
  const selected = signal(new Set<string>())
  const dragging = signal(false)
  const batch = (key: string) => tr("batchProcessing." + key)
  const target = () => p.state.overwrite() ? p.state.backup() : p.state.output()
  const targetLabel = () => batch(p.state.overwrite() ? "backupLocation" : "saveLocation")
  const allSelected = () => !!p.state.rows().length && p.state.rows().every(row => selected().has(row.path))
  const locked = () => p.state.trial() === "expired"
  return <View testID="image-compress-batch" class="min-h-0 flex-1 gap-4">
    <Heading title={batch("title")} />
    <View class="gap-4 pb-4">
      <Text class="text-sm text-foreground">{batch("overwriteSource")}</Text>
      <View class="items-start">
        <Toggle id="image-compress-overwrite" label={batch("overwriteSource")} checked={p.state.overwrite()}
          disabled={p.state.running()} onChange={() => p.state.overwrite.set(!p.state.overwrite())} preference />
      </View>
      <Text class="mt-3 text-sm text-foreground">{targetLabel()}</Text>
      <View class="flex-row overflow-hidden rounded border border-input">
        <Input class="h-8 min-w-0 flex-1 px-2 text-sm text-foreground" value={target()} readonly accessibilityLabel={targetLabel()} />
        <Icon id="destination" text="▱" label={tr("pickFolder")} disabled={p.state.picking() || p.state.running()} onPress={() => void p.state.pickDirectory()} />
      </View>
    </View>
    <View testID="image-compress-files" class="min-h-0 flex-1 rounded border border-border"
      onFileDragEnter={({ uris }) => dragging.set(uris.some(uri => uri.startsWith("file:")))}
      onFileDragLeave={() => dragging.set(false)}
      onFileDrop={({ uris }) => {
        dragging.set(false)
        if (p.state.running()) return
        const paths = uris.flatMap(uri => {
          if (!uri.startsWith("file:///")) return []
          try { return [decodeURIComponent(uri.slice(7))] } catch { return [] }
        })
        void p.state.scan(paths)
      }}>
      <View class="h-[60px] shrink-0 flex-row items-center justify-between border-b border-border px-5">
        <View class="flex-row items-center gap-1">
          <Text class="text-sm text-foreground">{batch("imageFiles")}</Text>
          <Icon id="run" text={locked() ? "🔒" : "▷"} label={locked() ? tr("expired") : tr("run")}
            disabled={locked() || p.state.running() || p.state.scanning() || p.state.loading() || !p.state.rows().length}
            onPress={() => void p.state.run(batch(p.state.overwrite() ? "backupDirTips" : "saveDirTips"), tr("trial"))} />
          <If when={p.state.running()}><Text class="text-xs text-muted-foreground">{tr("processing")}</Text></If>
        </View>
        <View class="flex-row items-center gap-1">
          <Icon id="add" text="+" label={tr("add")} disabled={p.state.picking() || p.state.running() || p.state.scanning()}
            onPress={() => void p.state.pickSources()} />
          <Icon id="remove" text="⌫" label={tr("remove")} disabled={!selected().size || p.state.running()}
            onPress={() => { p.state.remove(selected()); selected.set(new Set()) }} />
        </View>
      </View>
      <If when={dragging()} else={
        <View class="min-h-0 flex-1 px-4 pt-3">
          <View class="min-h-[42px] flex-row items-center gap-2 border-b border-border">
            <View class="w-7 shrink-0"><Check label={tr("selectAll")} checked={allSelected()} onChange={checked => selected.set(new Set(checked ? p.state.rows().map(row => row.path) : []))} compact /></View>
            <View class="w-6 shrink-0" />
            <Text class="min-w-0 flex-1 text-sm font-semibold text-muted-foreground">{tr("path")}</Text>
            <Text class="w-24 shrink-0 text-sm font-semibold text-muted-foreground sm:w-[140px]">{batch("beforeProcessing")}</Text>
            <Text class="w-24 shrink-0 text-sm font-semibold text-muted-foreground sm:w-[140px]">{batch("afterProcessing")}</Text>
          </View>
          <If when={p.state.scanning() || !p.state.rows().length}>
            <Text class="py-5 text-center text-sm text-muted-foreground">{tr(p.state.scanning() ? "scanning" : "noData")}</Text>
          </If>
          <Scroll class="min-h-0 flex-1">
            <Each of={p.state.rows()} key={row => row.path}>
              {(row, index) => <View class="min-h-11 flex-row items-center gap-2 border-b border-border py-2">
                <View class="w-7 shrink-0">
                  <Check label={String(index() + 1)} checked={selected().has(row().path)} compact onChange={checked => {
                    const next = new Set(selected())
                    if (checked) next.add(row().path)
                    else next.delete(row().path)
                    selected.set(next)
                  }} />
                </View>
                <View class="w-6 shrink-0" />
                <Text class="min-w-0 flex-1 text-sm text-foreground" style={{ numberOfLines: 1 }}
                  tooltip={<Tip text={row().path} />}>{row().path}</Text>
                <Meta item={row()} />
                <Meta item={row().result} pending={p.state.running() && !row().result} />
              </View>}
            </Each>
          </Scroll>
        </View>
      }>
        <Button class="m-6 min-h-24 flex-1 items-center justify-center rounded-lg border-2 border-dashed border-primary" onPress={() => void p.state.pickSources()}>
          <Text class="text-sm text-primary">{tr("drop")}</Text>
        </Button>
      </If>
    </View>
  </View>
}

function Preview(p: { state: Controller; kind: string; format: string }) {
  const key = () => p.kind === "compress" ? p.kind + "-" + p.format : p.kind
  const entry = () => p.state.preview(key())
  const result = () => entry().value
  const split = signal(50)
  const width = signal(0)
  const enlarged = signal("")
  const stats = (info: { width: number; height: number; size: number } | undefined) =>
    info ? info.width + "×" + info.height + " · " + size(info.size) : ""
  const compression = () => p.kind === "compress" || p.kind === "basic"
  return <View testID={"image-compress-preview-" + p.kind} class="gap-3 rounded border border-border bg-card p-4">
    <Heading title={tr(p.kind === "compress" ? "preview.compressionPreview" : "preview.effectPreview")} />
    <View class="flex-row flex-wrap items-center gap-2">
      <Input class="h-8 min-w-28 flex-1 rounded border border-input px-2 text-sm text-foreground"
        value={entry().path} readonly placeholder={tr("preview.selectImageFile")} />
      <Action id={"image-compress-pick-" + p.kind} label={tr("preview.selectImageFile")} disabled={p.state.picking()}
        onPress={() => void p.state.pickPreview(key(), p.kind, p.format)} />
      <Icon id={"refresh-" + p.kind} text="↻" label={tr("refresh")}
        disabled={!entry().path || entry().busy} onPress={() => void p.state.render(key(), p.kind, p.format, entry().path)} />
      <Icon id={"save-" + p.kind} text="↓" label={tr("save")} disabled={!result() || p.state.picking()}
        onPress={() => { const value = result(); if (value) void p.state.exportPreview(value) }} />
    </View>
    <If when={!!entry().error}>
      <Text class="text-sm text-destructive">{entry().error}</Text>
    </If>
    <If when={!result()}>
      <Text class="py-10 text-center text-sm text-muted-foreground">{tr(entry().busy ? "processing" : compression() ? "preview.selectFileForCompression" : "preview.selectFilePrompt")}</Text>
    </If>
    <If when={!!result()}>
      <If when={compression()}>
        <View class="flex-row flex-wrap gap-4">
          <Text class="text-sm text-foreground">{tr("preview.originalImage")} · {stats(result()?.original)}</Text>
          <Text class="text-sm text-foreground">{tr("preview.compressedImage")} · {stats(result()?.result)}</Text>
        </View>
        <View class="gap-2 rounded border border-border p-3">
          <Text class="text-sm font-semibold text-foreground">{tr("preview.compressionResult")}</Text>
          <Text class="text-sm text-muted-foreground">{tr("preview.compressionRatio")} {((1 - (result()?.result.size ?? 0) / (result()?.original.size || 1)) * 100).toFixed(1)}%</Text>
          <Text class="text-sm text-muted-foreground">{tr("preview.sizeReduction")} {(result()?.result.size ?? 0) > (result()?.original.size ?? 0) ? "−" : ""}{size(Math.abs((result()?.original.size ?? 0) - (result()?.result.size ?? 0)))}</Text>
          <Text class="text-sm text-foreground">{tr((result()?.result.size ?? 0) <= (result()?.original.size ?? 0) ? "preview.effectiveCompression" : "preview.largerAfterCompression")}</Text>
        </View>
      </If>
      <If when={p.kind === "compress" && !enlarged()} else={
        <View class="flex-row flex-wrap gap-3">
          <Each of={enlarged() ? [enlarged()] : ["before", "after"]} key={item => item}>
            {side => <View class="min-w-32 flex-1 items-center gap-2">
              <Button testID={"image-compress-expand-" + side()} class="w-full items-center" onPress={() => enlarged.set(enlarged() ? "" : side())}>
                <Image src={side() === "before" ? result()?.before : result()?.after} class="h-44 w-full object-contain" />
                <Text class="text-xs text-muted-foreground">{tr(side() === "before" ? "preview.original" : "preview.effect")}</Text>
              </Button>
            </View>}
          </Each>
        </View>
      }>
        <View class="h-56 overflow-hidden rounded bg-muted" onLayout={({ bounds }) => width.set(bounds.size.width)}>
          <Image src={result()?.after} class="absolute inset-0 h-full w-full object-contain" />
          <View class="absolute bottom-0 left-0 top-0 overflow-hidden" style={{ width: width() * split() / 100 }}>
            <Image src={result()?.before} class="h-full object-contain" style={{ width: width() }} />
          </View>
          <View class="absolute bottom-0 top-0 w-0.5 bg-primary" style={{ left: width() * split() / 100 }} />
        </View>
        <Slider testID="image-compress-comparison" accessibilityLabel={tr("preview.dragSliderPrompt")}
          value={split()} onChange={({ value }) => { if (typeof value === "number") split.set(value) }}
          trackClass="h-6 justify-center" indicatorClass="h-1.5 bg-muted" rangeClass="bg-primary" thumbClass="size-4 rounded-full bg-primary" />
        <View class="flex-row justify-between">
          <Action label={tr("preview.original")} onPress={() => enlarged.set("before")} />
          <Action label={tr("preview.effect")} onPress={() => enlarged.set("after")} />
        </View>
      </If>
    </If>
  </View>
}

export function createImageCompressTool(client: ToolClient) {
  const state = createImageController(client)
  function Page() {
    const active = signal("batch")
    const codec = signal("jpeg")
    effect(() => { void state.init() })
    return <View testID="image-compress-page" class="min-h-0 min-w-0 flex-1 px-3 pt-3">
      <View class="min-h-0 flex-1 overflow-hidden border border-input bg-card">
        <Scroll horizontal class="max-h-10 min-h-10 shrink-0 border-b border-border bg-muted">
          <Tabs class="flex-row">
            <Each of={[...tabs]} key={item => item[0]}>
              {item => <Tab testID={"image-compress-tab-" + item()[0]} selected={item()[0] === active()}
                onPress={() => active.set(item()[0])} class="h-10 shrink-0 justify-center px-5 selected:border-x selected:border-input selected:bg-card">
                <Text class={"text-sm font-medium " + (item()[0] === active() ? "text-primary" : "text-muted-foreground")}>{tr(item()[1] + ".title")}</Text>
              </Tab>}
            </Each>
          </Tabs>
        </Scroll>
        <If when={!!state.error()}>
          <Text class="px-6 pt-3 text-sm text-destructive">{state.error()}</Text>
        </If>
        <If when={active() === "batch"} else={
          <Scroll testID="image-compress-config-scroll" class="min-h-0 flex-1">
            <View class="gap-4 p-6">
              <If when={active() === "basic"}><Basic state={state} /></If>
              <If when={active() === "compress"}>
                <Heading title={tr("compressConfig.title")} />
                <View class="flex-row flex-wrap gap-2">
                  <Each of={codecs} key={item => item}>
                    {item => <Action id={"image-compress-codec-" + item()} label={tr("formats." + item())}
                      primary={codec() === item()} onPress={() => codec.set(item())} />}
                  </Each>
                </View>
                <Compression state={state} format={codec()} />
                <CommonCompression state={state} />
              </If>
              <If when={active() === "effects"}><Effects state={state} /></If>
              <If when={active() === "watermark"}><Watermark state={state} /></If>
              <If when={active() === "texture"}><Texture state={state} /></If>
              <If when={active() !== "watermark" && active() !== "texture" || state.get(active() + ".enabled") === true}>
                <Preview state={state} kind={active()} format={codec()} />
              </If>
            </View>
          </Scroll>
        }>
          <View class="min-h-0 flex-1 p-6"><Batch state={state} /></View>
        </If>
      </View>
    </View>
  }
  return { id: "ImageCompress", category: "images" as const, icon, label: () => tr("title"), page: () => <Page /> }
}
