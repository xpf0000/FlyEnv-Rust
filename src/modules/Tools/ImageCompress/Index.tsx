import arrow from "../../../../assets/icons/element-plus/ArrowRight.svg"
import lock from "../../../../assets/icons/lock.svg"
import Delete from "../../../../assets/icons/element-plus/Delete.svg"
import VideoPlay from "../../../../assets/icons/element-plus/VideoPlay.svg"
import Plus from "../../../../assets/icons/element-plus/Plus.svg"
import FolderOpened from "../../../../assets/icons/element-plus/FolderOpened.svg"
import { effect, Image, Scroll, type ScrollRef, signal, Text, View } from "nsh"
import { Button, Input, Tab, Tabs } from "nsh/base"
import { Check, Toggle, Tip } from "../../../components/UI"
import icon from "../../../../assets/icons/tools/image-compress.svg"
import type { ToolClient } from "../Client"
import type { ImageItem } from "../Wire"
import { createImageController, type Controller } from "./Controller"
import { Basic, codecs, CommonCompression, Compression, Effects, Heading, Texture, Watermark } from "./Config"
import { Preview } from "./Preview"
import { tr } from "./Labels"

const tabs = [
  ["batch", "batchProcessing"],
  ["basic", "basicConfig"],
  ["compress", "compressConfig"],
  ["effects", "effectsConfig"],
  ["watermark", "watermarkConfig"],
  ["texture", "textureConfig"],
] as const

function size(bytes: number) {
  const unit = bytes >= 1048576 ? 1048576 : bytes >= 1024 ? 1024 : 1
  return (unit === 1 ? bytes : (bytes / unit).toFixed(2)) + (unit === 1 ? " B" : unit === 1024 ? " KB" : " MB")
}

function Meta(p: { item: ImageItem | undefined; pending?: boolean }) {
  const info = () => p.item?.info
  return (
    <View class="w-24 shrink-0 items-start gap-1 lg:w-[152px]">
      <If when={!!p.item?.error}>
        <Text class="text-xs text-destructive">{p.item?.error}</Text>
      </If>
      <If when={!!info()}>
        <Text class="rounded border border-input px-2 text-xs text-primary">{info()?.format}</Text>
        <Text class="rounded border border-input px-2 text-xs text-success">
          {info()?.width}x{info()?.height}
        </Text>
        <Text class="rounded border border-input px-2 text-xs text-foreground">{size(info()?.size ?? 0)}</Text>
      </If>
      <If when={!!p.pending}>
        <Text class="text-xs text-muted-foreground">{tr("processing")}</Text>
      </If>
    </View>
  )
}

const small =
  "size-8 shrink-0 items-center justify-center rounded hover:bg-accent focus-visible:ring-2 focus-visible:ring-ring disabled:opacity-35"

function Icon(p: { id: string; source: typeof Plus; label: string; disabled?: boolean; onPress(): void }) {
  return (
    <Button
      testID={"image-compress-" + p.id}
      class={small}
      disabled={p.disabled}
      onPress={p.onPress}
      accessibilityLabel={p.label}
      tooltip={<Tip text={p.label} />}
    >
      <Image src={p.source} class="size-4 tint-primary" />
    </Button>
  )
}

function Batch(p: { state: Controller }) {
  const selected = signal(new Set<string>())
  const dragging = signal(false)
  const batch = (key: string) => tr("batchProcessing." + key)
  const target = () => (p.state.overwrite() ? p.state.backup() : p.state.output())
  const targetLabel = () => batch(p.state.overwrite() ? "backupLocation" : "saveLocation")
  const allSelected = () => !!p.state.rows().length && p.state.rows().every((row) => selected().has(row.path))
  const locked = () => p.state.trial() === "expired"
  return (
    <View testID="image-compress-batch" class="min-h-0 flex-1 gap-4">
      <Heading title={batch("title")} />
      <View class="gap-4 pb-4">
        <Text class="text-sm text-foreground">{batch("overwriteSource")}</Text>
        <View class="items-start">
          <Toggle
            id="image-compress-overwrite"
            label={batch("overwriteSource")}
            checked={p.state.overwrite()}
            disabled={p.state.running()}
            onChange={() => p.state.overwrite.set(!p.state.overwrite())}
            preference
          />
        </View>
        <Text class="mt-3 text-sm text-foreground">{targetLabel()}</Text>
        <View class="flex-row overflow-hidden rounded border border-input">
          <Input
            class="h-8 min-w-0 flex-1 px-2 text-sm text-foreground"
            value={target()}
            readonly
            accessibilityLabel={targetLabel()}
          />
          <Icon
            id="destination"
            source={FolderOpened}
            label={tr("pickFolder")}
            disabled={p.state.picking() || p.state.running()}
            onPress={() => void p.state.pickDirectory()}
          />
        </View>
      </View>
      <View
        testID="image-compress-files"
        class="min-h-0 flex-1 rounded border border-border"
        onFileDragEnter={({ uris }) => dragging.set(uris.some((uri) => uri.startsWith("file:")))}
        onFileDragLeave={() => dragging.set(false)}
        onFileDrop={({ uris }) => {
          dragging.set(false)
          if (p.state.running()) return
          const paths = uris.flatMap((uri) => {
            if (!uri.startsWith("file:///")) return []
            try {
              return [decodeURIComponent(uri.slice(7))]
            } catch {
              return []
            }
          })
          void p.state.scan(paths)
        }}
      >
        <View class="h-[60px] shrink-0 flex-row items-center justify-between border-b border-border px-5">
          <View class="flex-row items-center gap-1">
            <Text class="text-sm text-foreground">{batch("imageFiles")}</Text>
            <Icon
              id="run"
              source={locked() ? lock : VideoPlay}
              label={locked() ? tr("expired") : tr("run")}
              disabled={locked() || p.state.running() || p.state.scanning() || p.state.loading() || !p.state.rows().length}
              onPress={() => void p.state.run(batch(p.state.overwrite() ? "backupDirTips" : "saveDirTips"), tr("trial"))}
            />
            <If when={p.state.running()}>
              <Text class="text-xs text-muted-foreground">{tr("processing")}</Text>
            </If>
          </View>
          <View class="flex-row items-center gap-1">
            <Icon
              id="add"
              source={Plus}
              label={tr("add")}
              disabled={p.state.picking() || p.state.running() || p.state.scanning()}
              onPress={() => void p.state.pickSources()}
            />
            <Icon
              id="remove"
              source={Delete}
              label={tr("remove")}
              disabled={!selected().size || p.state.running()}
              onPress={() => {
                p.state.remove(selected())
                selected.set(new Set())
              }}
            />
          </View>
        </View>
        <If
          when={dragging()}
          else={
            <View class="min-h-0 flex-1 px-4 pt-3">
              <View class="min-h-[42px] flex-row items-center gap-2 border-b border-border">
                <View class="w-7 shrink-0">
                  <Check
                    label={tr("selectAll")}
                    checked={allSelected()}
                    onChange={(checked) => selected.set(new Set(checked ? p.state.rows().map((row) => row.path) : []))}
                    compact
                  />
                </View>
                <Text class="w-6 shrink-0 text-xs text-muted-foreground">#</Text>
                <Text class="min-w-0 flex-1 text-sm font-semibold text-muted-foreground">{tr("path")}</Text>
                <Text class="w-24 shrink-0 text-sm font-semibold text-muted-foreground lg:w-[152px]">{batch("beforeProcessing")}</Text>
                <Text class="w-24 shrink-0 text-sm font-semibold text-muted-foreground lg:w-[152px]">{batch("afterProcessing")}</Text>
              </View>
              <If when={!p.state.rows().length}>
                <Text class="py-5 text-center text-sm text-muted-foreground">{tr(p.state.scanning() ? "scanning" : "noData")}</Text>
              </If>
              <Scroll class="min-h-0 flex-1">
                <Each of={p.state.rows()} key={(row) => row.path}>
                  {(row, index) => (
                    <View class="min-h-11 flex-row items-center gap-2 border-b border-border py-2">
                      <View class="w-7 shrink-0">
                        <Check
                          label={String(index() + 1)}
                          checked={selected().has(row().path)}
                          compact
                          onChange={(checked) => {
                            const next = new Set(selected())
                            if (checked) next.add(row().path)
                            else next.delete(row().path)
                            selected.set(next)
                          }}
                        />
                      </View>
                      <Text class="w-6 shrink-0 text-xs text-muted-foreground">{index() + 1}</Text>
                      <Button
                        class="group min-w-0 flex-1"
                        tooltip={<Tip text={row().path} />}
                        onPress={() => p.state.reveal(row().path)}
                      >
                        <Text
                          class="text-sm text-foreground group-hover:text-warning"
                          style={{ numberOfLines: 1, textOverflow: "ellipsis-middle" }}
                        >
                          {row().path}
                        </Text>
                      </Button>
                      <Meta item={row()} pending={p.state.scanning() && !row().info && !row().error} />
                      <Meta item={row().result} pending={p.state.running() && !row().result} />
                    </View>
                  )}
                </Each>
              </Scroll>
            </View>
          }
        >
          <Button
            class="m-6 min-h-24 flex-1 items-center justify-center rounded-lg border-2 border-dashed border-warning"
            onPress={() => void p.state.pickSources()}
          >
            <Text class="text-sm text-primary">{tr("drop")}</Text>
          </Button>
        </If>
      </View>
    </View>
  )
}

export function createImageCompressTool(client: ToolClient) {
  const state = createImageController(client)
  function Page() {
    const active = signal("batch")
    let strip!: ScrollRef
    const available = signal(0)
    const required = signal(0)
    const overflow = () => required() > available() + 1
    const offsets = new Map<string, number>()
    const codec = signal("jpeg")
    effect(() => {
      void state.init()
    })
    return (
      <View testID="image-compress-page" class="min-h-0 min-w-0 flex-1 px-3 pt-3">
        <View class="min-h-0 flex-1 overflow-hidden border border-input bg-card">
          <View
            class="h-10 shrink-0 flex-row border-b border-border bg-muted"
            onLayout={({ bounds }) => available.set(bounds.size.width)}
          >
            <If when={overflow()}>
              <Button
                class="w-5 items-center justify-center"
                accessibilityLabel={tr("previous")}
                onPress={() => strip.scrollTo({ x: 0 })}
              >
                <Image src={arrow} class="size-3 rotate-180 tint-muted-foreground" />
              </Button>
            </If>
            <Scroll ref={strip} horizontal scrollbar={false} class="min-w-0 flex-1">
              <Tabs class="flex-row" onLayout={({ bounds }) => required.set(bounds.size.width)}>
                <Each of={[...tabs]} key={(item) => item[0]}>
                  {(item) => (
                    <Tab
                      testID={"image-compress-tab-" + item()[0]}
                      selected={item()[0] === active()}
                      onPress={() => active.set(item()[0])}
                      class="h-10 shrink-0 justify-center px-5 selected:border-x selected:border-input selected:bg-card"
                    >
                      <Text class={"text-sm font-medium " + (item()[0] === active() ? "text-primary" : "text-muted-foreground")}>
                        {tr(item()[1] + ".title")}
                      </Text>
                    </Tab>
                  )}
                </Each>
              </Tabs>
            </Scroll>
            <If when={overflow()}>
              <Button class="w-5 items-center justify-center" accessibilityLabel={tr("next")} onPress={() => strip.scrollToEnd()}>
                <Image src={arrow} class="size-3 tint-muted-foreground" />
              </Button>
            </If>
          </View>
          <If when={!!state.error()}>
            <Text class="px-6 pt-3 text-sm text-destructive">{state.error()}</Text>
          </If>
          <If
            when={active() === "batch"}
            else={
              <Each of={[active()]} key={(name) => name}>
                {(page) => (
                  <View class="min-h-0 flex-1 p-6">
                    <Scroll
                      testID="image-compress-config-scroll"
                      class="min-h-0 flex-1"
                      contentOffset={{ y: offsets.get(page()) ?? 0 }}
                      onScroll={({ offset }) => offsets.set(page(), offset.y)}
                    >
                      <View class={page() === "texture" || page() === "watermark" ? "gap-6" : "gap-4"}>
                        <If when={page() === "basic"}>
                          <Basic state={state} />
                        </If>
                        <If when={page() === "compress"}>
                          <Heading title={tr("compressConfig.title")} />
                          <View class="flex-row border-b border-input">
                            <Each of={codecs} key={(item) => item}>
                              {(item) => (
                                <Button
                                  testID={"image-compress-codec-" + item()}
                                  class="h-10 justify-center border-l border-t border-input px-4"
                                  onPress={() => codec.set(item())}
                                >
                                  <Text class={codec() === item() ? "text-sm text-primary" : "text-sm text-muted-foreground"}>
                                    {tr("formats." + item())}
                                  </Text>
                                </Button>
                              )}
                            </Each>
                          </View>
                          <Compression state={state} format={codec()} />
                          <CommonCompression state={state} />
                        </If>
                        <If when={page() === "effects"}>
                          <Effects state={state} />
                        </If>
                        <If when={page() === "watermark"}>
                          <Watermark state={state} />
                        </If>
                        <If when={page() === "texture"}>
                          <Texture state={state} />
                        </If>
                        <If when={(page() !== "watermark" && page() !== "texture") || state.get(page() + ".enabled") === true}>
                          <Preview state={state} kind={page()} format={codec()} />
                        </If>
                      </View>
                    </Scroll>
                  </View>
                )}
              </Each>
            }
          >
            <View class="min-h-0 flex-1 p-6">
              <Batch state={state} />
            </View>
          </If>
        </View>
      </View>
    )
  }
  return { id: "ImageCompress", category: "images" as const, icon, label: () => tr("title"), page: () => <Page /> }
}
