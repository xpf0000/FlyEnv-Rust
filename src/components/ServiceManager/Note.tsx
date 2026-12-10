import { signal, Text } from "nsh"
import { Button, Input } from "nsh/base"
import { t } from "../../lang/index"
import { faint, Tip } from "../UI/index"
import type { ServiceManagerProvider } from "./Provider"

export function Note(p: { bin: string; notes: NonNullable<ServiceManagerProvider["notes"]> }) {
  const editing = signal(false),
    draft = signal(""),
    busy = signal(false),
    error = signal("")
  const save = async () => {
    if (!editing() || busy()) return
    busy.set(true)
    try {
      if (draft().trim() !== p.notes.get(p.bin)) await p.notes.save(p.bin, draft())
      editing.set(false)
    } catch (cause) {
      error.set(String(cause))
    } finally {
      busy.set(false)
    }
  }
  return (
    <If
      when={editing()}
      else={
        <Button
          testID={"note-" + encodeURIComponent(p.bin)}
          accessibilityLabel={t("editNote")}
          tooltip={<Tip text={p.notes.get(p.bin) || t("editNote")} />}
          onPress={() => {
            draft.set(p.notes.get(p.bin))
            error.set("")
            editing.set(true)
          }}
          class="h-8 justify-center px-1 rounded focus-visible:outline"
        >
          <Text class={faint} style={{ numberOfLines: 1 }}>
            {p.notes.get(p.bin) || "—"}
          </Text>
        </Button>
      }
    >
      <Input
        testID={"edit-note-" + encodeURIComponent(p.bin)}
        accessibilityLabel={t("editNote")}
        autoFocus
        maxLength={200}
        disabled={busy()}
        value={draft()}
        onChange={({ value }) => draft.set(value)}
        onSubmit={() => void save()}
        onBlur={() => void save()}
        onKeyPress={(e) => {
          if (e.key === "Escape" && !busy()) editing.set(false)
        }}
        class="h-8 rounded border border-input px-2 text-sm text-foreground"
      />
      <If when={!!error()}>
        <Text class="text-xs text-destructive">{error()}</Text>
      </If>
    </If>
  )
}
