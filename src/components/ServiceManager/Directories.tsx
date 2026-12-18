import { cleanup, Image, reduceMotion, Scroll, signal, Text, View, windowSize } from "nsh"
import { Button, Dialog, Tooltip } from "nsh/base"
import { registerMessages, t } from "../../lang"
import { fail } from "../../core/Notification"
import { BackendError } from "../../bridge"
import { ScanDirectoriesChanged } from "../../core/Module/VersionPreferences"
import { Action, button, font } from "../UI"
import { icon } from "../UI/icons"
import type { ServiceManagerProvider } from "./Provider"

registerMessages("scanDirs", {
  title: ["Custom Version Folder Path", "自定义版本路径"],
  hint: ["Customize the version path, it will automatically find the executable file in the bin&sbin directory of this path.",
    "自定义版本路径, 会自动在此路径的bin&sbin目录下, 查找可执行文件"],
  changed: ["The scan folders changed. Reload the list before saving.", "扫描目录已变更，请重新载入列表后再修改。"],
})

export function DirectoryButton(p: { compact?: boolean; open(): void }) {
  return (
    <Button testID="service-directories" accessibilityLabel={t("scanDirs.title")}
      class={button + (p.compact ? " size-5" : " size-[30px]")} onPress={p.open}
      tooltip={<Tooltip delay={600} placement="top" class="rounded border border-border bg-popover p-3 shadow-md"
        style={{ maxWidth: windowSize().width - 16 }}>
        <Text class="text-base text-popover-foreground">{t("scanDirs.hint")}</Text>
      </Tooltip>}>
      <Image src={icon("folder-add")} class={p.compact ? "size-3.5 tint-foreground" : "size-5 tint-foreground"} />
    </Button>
  )
}

type Source = NonNullable<ServiceManagerProvider["directories"]>

// The same module can reopen its dialog while a previous view is being disposed.
const writes = new WeakMap<Source, Promise<void>>()

export function Directories(p: { provider: Source; close(): void }) {
  const source = p.provider
  const pending = signal(false)
  const ready = signal(false)
  const paths = signal<string[]>([])
  const error = signal("")
  let active = true
  let changed = false
  let retry: (() => Promise<void>) | undefined

  // Writes persist immediately. Only a changed, closed dialog owns a rescan,
  // including when the user added and removed the very same directory.
  const refresh = () => {
    if (!changed) return
    changed = false
    void source.refresh().catch(fail)
  }
  cleanup(() => {
    active = false
    if (!pending()) refresh()
  })
  const close = () => { if (!pending()) p.close() }
  const run = async (work: () => Promise<void>) => {
    if (!active || pending()) return
    pending.set(true)
    error.set("")
    retry = undefined
    try {
      await work()
    } catch (cause) {
      if (active) {
        const changedFolders = cause instanceof ScanDirectoriesChanged ||
          cause instanceof BackendError && cause.code === "conflict"
        if (changedFolders) retry = load
        error.set(changedFolders ? t("scanDirs.changed") : String(cause))
      }
      else fail(cause)
    } finally {
      if (active) pending.set(false)
      else refresh()
    }
  }
  const load = async () => {
    retry = load
    const previous = writes.get(source)
    if (previous) await previous.catch(() => {}) // The initiating view reports the failure.
    if (!active) return
    if (source.load) await source.load()
    if (!active) return
    paths.set([...source.get()])
    ready.set(true)
  }
  void run(load)
  const save = async (next: string[], expected: readonly string[]) => {
    retry = () => save(next, expected)
    const writing = source.save(next, expected)
    writes.set(source, writing)
    try {
      await writing
    } finally {
      if (writes.get(source) === writing) writes.delete(source)
    }
    changed = true
    if (active) paths.set([...source.get()])
  }
  const choose = (index?: number) => run(async () => {
    const expected = paths()
    const chosen = await source.choose()
    if (!active || !chosen) return
    const next = [...expected]
    if (index === undefined) next.push(chosen)
    else {
      if (chosen === next[index]) return
      next[index] = chosen
    }
    await save(next, expected)
  })
  const remove = (at: number) => run(() => {
    const expected = paths()
    return save(expected.filter((_, index) => index !== at), expected)
  })
  const height = () => Math.max(105, 40 + paths().length * 62)
  const tool = button + " group items-center justify-center"
  const tint = " tint-disabled dark:tint-white group-hover:tint-primary"
  return (
    <Dialog testID="scan-directories" backdropTestID="scan-directories-backdrop" accessibilityLabel={t("scanDirs.title")}
      animation={reduceMotion() ? "none" : "fade"} backdropClass="bg-black/50"
      closeOnEscape={!pending()} closeOnBackdropPress={!pending()}
      onOpenChange={({open}) => { if (!open) close() }}
      class="mx-auto mb-auto rounded bg-form-surface p-4 shadow-lg"
      style={{ width: Math.min(500, windowSize().width - 32), marginTop: windowSize().height * 0.15 }}>
      <View class="h-[40.5px] flex-row justify-between">
        <Text class="flex-1 text-lg text-foreground" style={{ numberOfLines: 1 }}>{t("scanDirs.title")}</Text>
        <Button testID="close-scan-directories" accessibilityLabel={t("close")}
          class={tool + " -mr-4 -mt-4 size-12"} disabled={pending()} onPress={close}>
          <Image src={icon("close")} class="size-3 tint-disabled group-hover:tint-primary" />
        </Button>
      </View>
      <View class="mx-[10px] mb-[5px]">
        <View class="h-[43px] items-end">
          <Button testID="add-scan-directory" accessibilityLabel={t("add")} disabled={pending() || !ready()}
            class={tool + " -mr-[5px] size-7"} onPress={() => void choose()}>
            <Image src={icon("Plus")} class="size-[18px] tint-foreground group-hover:tint-primary" />
          </Button>
        </View>
        <Scroll class="rounded-lg bg-form-panel"
          style={{ height: Math.min(height(), Math.max(80, windowSize().height * 0.85 - (error() ? 224 : 146))) }}>
          <View class="p-5">
            <Each of={paths()} key="index">
              {(path, index) => (
                <View class="mb-5 h-[42px] flex-row items-end">
                  <View class="h-full flex-1 min-w-0 justify-center border-b border-form-line mr-[30px]">
                    <Text class={font + " select-text"} style={{numberOfLines: 1, textOverflow: "ellipsis"}}
                      accessibilityLabel={path()}>{path()}</Text>
                  </View>
                  <Button testID={"replace-scan-directory-" + index()} accessibilityLabel={t("serviceTable.change")}
                    disabled={pending()} class={tool + " size-[18px]"} onPress={() => void choose(index())}>
                    <Image src={icon("folder")} class={"size-[18px]" + tint} />
                  </Button>
                  <Button testID={"remove-scan-directory-" + index()} accessibilityLabel={t("remove")}
                    disabled={pending()} class={tool + " ml-3 size-[19px]"} onPress={() => void remove(index())}>
                    <Image src={icon("delete")} class={"size-[19px]" + tint} />
                  </Button>
                </View>
              )}
            </Each>
          </View>
        </Scroll>
        <If when={!!error()}>
          <View class="mt-2 flex-row items-center gap-2">
            <Text class="flex-1 select-text text-sm text-destructive" style={{numberOfLines: 3}}>{error()}</Text>
            <If when={!!retry}>
              <Action id="directory-retry" label={t("retry")} onPress={() => { if (retry) void run(retry) }} />
            </If>
          </View>
        </If>
      </View>
    </Dialog>
  )
}
