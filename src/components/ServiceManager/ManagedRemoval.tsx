import { cleanup, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import type { Installation } from "../../bridge"
import { fail } from "../../core/Notification"
import { registerMessages, t } from "../../lang"
import { Action, Field, font } from "../UI"

registerMessages("versionDelete", {
  attention: ["Attention", "注意"],
  force: ["Force Delete", "强制删除"],
  manual: [
    "Click Confirm to open the folder for manual removal. Force Delete is available only for directories managed by FlyEnv.",
    "点击确定可打开文件夹并手动删除。仅 FlyEnv 管理的目录支持强制删除。",
  ],
  warning: [
    "This permanently deletes the directory below and all files and subfolders inside it, including any data. This cannot be undone.",
    "此操作会永久删除下方目录及其中的所有文件和子目录，包括数据。此操作无法撤销。",
  ],
  input: ["Type Force Delete exactly to confirm deletion.", "请输入 Force Delete（区分大小写）以确认删除。"],
  changed: ["The installation changed. Refresh the list.", "安装已变更，请刷新列表。"],
})

const phrase = "Force Delete"

export function managedRemoval(reveal: (bin: string) => Promise<void>) {
  const target = signal<{ item: Installation; note: string } | null>(null)
  const force = signal(false)
  const text = signal("")
  let resolve: ((answer: string | false) => void) | undefined
  const finish = (answer: string | false = false) => {
    const done = resolve
    resolve = undefined
    target.set(null)
    done?.(answer)
  }
  const ask = (item: Installation, note: string) => new Promise<string | false>(done => {
    if (resolve) return done(false)
    force.set(false)
    text.set("")
    resolve = done
    target.set({ item, note })
  })

  function Prompt() {
    cleanup(() => finish())
    const open = () => {
      const dir = target()
      finish()
      if (dir) void reveal(dir.item.bin).catch(fail)
    }
    const accept = () => {
      if (force() && text() === phrase) finish(text())
    }
    return (
      <Dialog open={!!target()} testID="version-delete" role="alertdialog" animation="fade"
        accessibilityLabel={t("versionDelete.attention")} onOpenChange={({ open }) => { if (!open) finish() }}
        backdropClass="bg-overlay" class="m-auto rounded-lg border border-border bg-card p-5"
        style={{ width: Math.min(600, windowSize().width - 36) }}>
        <View class="gap-4">
          <Text class="text-base font-semibold text-foreground">{t("versionDelete.attention")}</Text>
          <Text class={font}>{t(force() ? "versionDelete.warning" : "versionDelete.manual")}</Text>
          <If when={!!target()?.note}>
            <Text class={font + " select-text"}>{t("note")}　{target()?.note}</Text>
          </If>
          <If when={force()}>
            <Text class="select-text text-sm text-destructive">{target()?.item.installDir}</Text>
            <Text class={font}>{t("versionDelete.input")}</Text>
            <Field autoFocus id="version-delete-input" value={text()} onChange={value => text.set(value)}
              onSubmit={accept} placeholder={phrase} />
          </If>
          <View class="flex-row items-center justify-end gap-2">
            <If when={!force()}>
              <Action id="version-delete-force" label={t("versionDelete.force")} onPress={() => force.set(true)} />
            </If>
            <Action id="version-delete-cancel" label={t("cancel")} onPress={() => finish()} />
            <Action primary id="version-delete-confirm" label={t("confirm")} disabled={force() && text() !== phrase}
              onPress={() => force() ? accept() : open()} />
          </View>
        </View>
      </Dialog>
    )
  }
  return { ask, close: () => finish(), view: Prompt }
}
