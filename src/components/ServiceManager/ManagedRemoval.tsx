import { cleanup, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import type { Installation } from "../../bridge"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { Action, Field, IconButton, font } from "../UI"

registerMessages("versionDelete", {
  ok: ["OK", "确定"],
  attention: ["Attention", "注意"],
  force: ["Force Delete", "强制删除"],
  manual: [
    "Click OK to open the folder for manual removal. Force Delete is available only for directories managed by FlyEnv.",
    "点击确定可打开文件夹并手动删除。仅 FlyEnv 管理的目录支持强制删除。",
  ],
  warning: [
    "This permanently deletes the directory below and all files and subfolders inside it, including any data. It does not just remove a link or a list entry. This cannot be undone.",
    "此操作会永久删除下方目录及其中的所有文件和子目录，包括数据。它不是仅删除链接或列表记录。此操作无法撤销。",
  ],
  input: [
    "Type Force Delete exactly to confirm deletion:",
    "请输入 Force Delete（区分大小写）以确认删除：",
  ],
  changed: ["The installation changed. Refresh the list.", "安装已变更，请刷新列表。"],
})

type RemovalTarget = Pick<Installation, "bin" | "installDir">
const phrase = "Force Delete"

export function managedRemoval(reveal: (bin: string) => Promise<void>) {
  const target = signal<{ item: RemovalTarget; note: string } | null>(null)
  const force = signal(false)
  const verified = signal(false)
  const text = signal("")
  let resolve: ((answer: string | false) => void) | undefined
  const finish = (answer: string | false = false) => {
    const done = resolve
    resolve = undefined
    force.set(false)
    text.set("")
    target.set(null)
    done?.(answer)
  }
  const ask = (item: RemovalTarget, note: string, inspect: () => Promise<boolean>) => new Promise<string | false>(done => {
    if (resolve) return done(false)
    force.set(false)
    text.set("")
    resolve = done
    verified.set(false)
    target.set({ item, note })
    void inspect().then(valid => {
      if (resolve === done) verified.set(valid)
    }).catch(error => { if (resolve === done) fail(error) })
  })

  function Prompt() {
    cleanup(() => finish())
    const open = () => {
      const dir = target()
      finish()
      if (dir) void reveal(dir.item.bin).catch(fail)
    }
    const accept = () => {
      if (verified() && force() && text() === phrase) finish(text())
    }
    const back = () => {
      text.set("")
      force.set(false)
    }
    const frame = "mx-auto mb-auto rounded-lg border border-border bg-card p-5"
    const width = () => Math.min(600, windowSize().width - 36)
    return (
      <>
        <Dialog open={!!target()} testID="version-delete" role="alertdialog" animation="fade"
          accessibilityLabel={t("versionDelete.attention")} onOpenChange={({ open }) => { if (!open) finish() }}
          backdropClass="bg-overlay" class={frame} style={{ width: width(), marginTop: windowSize().height * 0.15 }}>
          <View class="gap-4">
            <View class="flex-row items-center justify-between">
              <Text class="text-base font-semibold text-foreground">{t("versionDelete.attention")}</Text>
              <IconButton name="close" label={t("close")} onPress={() => finish()} />
            </View>
            <Text class={font}>{t("versionDelete.manual")}</Text>
            <If when={!!target()?.note}>
              <Text class={font + " select-text"}>{t("note")}　{target()?.note}</Text>
            </If>
            <View class="flex-row items-center justify-end gap-2">
              <If when={verified()}>
                <Action tone="warning" id="version-delete-force" label={t("versionDelete.force")} onPress={() => force.set(true)} />
              </If>
              <Action id="version-delete-cancel" label={t("cancel")} onPress={() => finish()} />
              <Action primary id="version-delete-reveal" label={t("versionDelete.ok")} onPress={open} />
            </View>
          </View>
        </Dialog>
        <Dialog open={force()} testID="version-delete-prompt" role="alertdialog" animation="fade"
          accessibilityLabel={t("versionDelete.force")} accessibilityDescription={t("versionDelete.warning")}
          closeOnBackdropPress={false} onOpenChange={({ open }) => { if (!open) back() }}
          backdropClass="bg-overlay" class={frame} style={{ width: width(), marginTop: windowSize().height * 0.15 }}>
          <View class="gap-4">
            <View class="flex-row items-center justify-between">
              <Text class="text-base font-semibold text-foreground">{t("versionDelete.force")}</Text>
              <IconButton name="close" label={t("close")} onPress={back} />
            </View>
            <Text class={font}>{t("versionDelete.warning")}</Text>
            <Text class="select-text text-sm font-semibold text-foreground">{target()?.item.installDir}</Text>
            <Text class={font}>{t("versionDelete.input")}</Text>
            <Field autoFocus id="version-delete-input" value={text()} onChange={value => text.set(value)}
              onSubmit={accept} placeholder={phrase} />
            <View class="flex-row items-center justify-end gap-2">
              <Action id="version-delete-back" label={t("cancel")} onPress={back} />
              <Action tone="destructive" id="version-delete-confirm" label={t("versionDelete.ok")}
                disabled={text() !== phrase} onPress={accept} />
            </View>
          </View>
        </Dialog>
      </>
    )
  }
  return { ask, close: () => finish(), view: Prompt }
}
