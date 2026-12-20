import { FlyEnv } from "flyenv-native"
import { cleanup, Image, reduceMotion, Scroll, signal, Text, View, type ScrollRef } from "nsh"
import { Button } from "nsh/base"
import icon from "../../../assets/icons/fileinfo.svg"
import upload from "../../../assets/icons/tools/base64-upload.svg"
import { button, font } from "../../components/UI"
import { fail } from "../../core/Notification"
import { droppedPath } from "./Base64File"
import type { ToolClient } from "./Client"
import { toolText as tr } from "./lang"
import { formatLocalDate, fromEpoch } from "./TimestampDate"
import type { FileHashes, FileStats } from "./Wire"

function sizeLabel(bytes: number) {
  const power = bytes ? Math.floor(Math.log(bytes) / Math.log(1024)) : 0
  return Number((bytes / 1024 ** power).toFixed(2)) + " " + ["Bytes", "KB", "MB", "GB", "TB", "PB", "EB"][power]
}

function iso(ms: number) {
  const local = fromEpoch(ms)
  const offset = Math.trunc((local.wall.valueOf() - local.epoch) / 60000)
  const minutes = Math.abs(offset)
  const pad = (n: number) => String(n).padStart(2, "0")
  return formatLocalDate(local) + (offset === 0 ? "Z" :
    (offset < 0 ? "-" : "+") + pad(Math.floor(minutes / 60)) + ":" + pad(minutes % 60))
}

const cell = "min-h-10 justify-center border-b border-border px-3 py-2"
function Row(p: { label: string; value: string; raw?: number }) {
  return <View>
    <View class="flex-row bg-muted">
      <View class={cell + " flex-1"}><Text class="text-sm font-semibold text-foreground">{p.label}</Text></View>
      <If when={p.raw !== undefined}><View class={cell + " flex-1 border-l"} /></If>
    </View>
    <View class="flex-row bg-card">
      <View class={cell + " min-w-0 flex-1"}><Text testID={"fi-" + p.label} class={font}>{p.value}</Text></View>
      <If when={p.raw !== undefined}>
        <View class={cell + " min-w-0 flex-1 border-l"}><Text class={font}>{String(p.raw)}</Text></View>
      </If>
    </View>
  </View>
}

function Page(p: { client: ToolClient }) {
  const path = signal("")
  const stats = signal<FileStats | null>(null)
  const hashes = signal<FileHashes | null>(null)
  const error = signal(false)
  const picking = signal(false)
  const dragging = signal(false)
  const height = signal(0)
  let scroll!: ScrollRef
  let generation = 0
  let alive = true
  let job: number | undefined
  let timer: ReturnType<typeof setTimeout>
  const cancel = (id: number) => void p.client.specific("cancelFileInfo", { id }).catch(fail)
  function stop() {
    generation++
    clearTimeout(timer)
    if (job !== undefined) cancel(job)
    job = undefined
  }
  cleanup(() => { alive = false; stop() })

  async function inspect(file: string) {
    if (!alive || !file || (file === path() && !error())) return
    stop()
    const request = generation
    path.set(file)
    error.set(false)
    hashes.set(null)
    stats.set(null)
    try {
      const metadata = await p.client.specific("fileStat", { path: file })
      if (request !== generation) return cancel(metadata.id)
      stats.set(metadata)
      job = metadata.id
      const result = await p.client.specific("fileHashes", { id: job })
      if (request === generation) hashes.set(result)
    } catch {
      if (request === generation) error.set(true)
    } finally {
      if (request === generation) {
        job = undefined
        timer = setTimeout(() => scroll.scrollToEnd({ animated: !reduceMotion() }), 50)
      }
    }
  }

  async function choose() {
    if (picking()) return
    picking.set(true)
    try {
      const file = await FlyEnv.chooseProjectLaunchFile()
      if (file) void inspect(file)
    } catch (reason) {
      if (alive) fail(reason)
    } finally {
      if (alive) picking.set(false)
    }
  }

  return <View testID="fi-drop" class="min-h-0 flex-1" onLayout={({ bounds }) => height.set(bounds.size.height)}
    onFileDragEnter={() => dragging.set(true)} onFileDragLeave={() => dragging.set(false)}
    onFileDrop={({ uris }) => {
      dragging.set(false)
      const file = droppedPath(uris)
      if (file && !picking()) void inspect(file)
    }}>
    <Scroll ref={scroll} testID="fi-scroll" class="min-h-0 flex-1">
      <View class="shrink-0 items-center justify-center" style={{ height: height() }}>
        <Button testID="fi-open" onPress={choose} disabled={picking()} accessibilityLabel={tr("fileDrop")}
          class={button + " h-[70%] w-[70%] gap-5 rounded-[10px] border-2 border-dashed " +
            (dragging() ? "border-primary bg-accent" : "border-border dark:border-foreground")}>
          <Image class="size-[100px] object-contain tint-foreground" src={upload} />
          <Text class="text-center text-sm text-foreground">{tr("fileDrop")}</Text>
        </Button>
      </View>
      <If when={!!path()}>
        <View selectable testID="fi-result" class="shrink-0 px-3 py-10">
          <Text class="mb-4 text-base font-semibold text-foreground">{path()}</Text>
          <If when={!!stats()}>
            <View class="border-x border-t border-border">
              <Row label="file size" raw={stats()!.size} value={sizeLabel(stats()!.size)} />
              <Row label="create time" raw={stats()!.birth} value={iso(stats()!.birth)} />
              <Row label="change time" raw={stats()!.change} value={iso(stats()!.change)} />
              <Row label="access time" raw={stats()!.access} value={iso(stats()!.access)} />
              <Row label="modify time" raw={stats()!.modified} value={iso(stats()!.modified)} />
              <Row label="MD5" value={hashes()?.md5 ?? ""} />
              <Row label="SHA-1" value={hashes()?.sha1 ?? ""} />
              <Row label="SHA-256" value={hashes()?.sha256 ?? ""} />
              <Row label="SHA-512" value={hashes()?.sha512 ?? ""} />
              <Row label="SHA-512-Base64" value={hashes()?.sha512Base64 ?? ""} />
            </View>
          </If>
          <If when={error()}><Text testID="fi-error" class="text-sm text-destructive">{tr("fileInfoError")}</Text></If>
        </View>
      </If>
    </Scroll>
  </View>
}

export function createFileInfoTool(client: ToolClient) {
  return { id: "FileInfo", icon, category: "development", label: () => tr("toolFileInfo"), page: () => <Page client={client} /> }
}
