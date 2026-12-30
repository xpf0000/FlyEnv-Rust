import { effect, keymap, signal, Text, View, type InputRef } from "nsh"
import { Button, Input } from "nsh/base"
import { t } from "../../lang/index"
import { button, font, Glyph, Tip } from "../UI/index"
import type { NoteIdentity } from "../../core/Module/VersionPreferences"
import type { ServiceManagerProvider } from "./Provider"

export function Note(p: { bin: string; row?: NoteIdentity; notes: NonNullable<ServiceManagerProvider["notes"]> }) {
  const editing = signal(false),
    draft = signal(""),
    focused = signal(false),
    composing = signal(false),
    busy = signal(false),
    error = signal("")
  let input: InputRef | null = null
  const suffix = () => encodeURIComponent(p.bin)
  effect(() => {
    if (editing() && focused() && !busy() && !composing()) {
      return keymap.bind("escape", () => editing.set(false), { when: "always" })
    }
  })
  const edit = () => {
    if (editing() || busy()) return
    composing.set(false)
    draft.set(p.notes.get(p.bin, p.row))
    error.set("")
    editing.set(true)
  }
  const save = async () => {
    if (!editing() || busy()) return
    const value = draft().trim()
    busy.set(true)
    error.set("")
    try {
      if (value !== p.notes.get(p.bin, p.row)) await p.notes.save(p.bin, value, p.row)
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
        <View class="group/note h-8 flex-row items-center gap-1.5">
          <View
            testID={"note-cell-" + suffix()}
            class="min-w-0 flex-1 h-8 justify-center"
            focusable={false}
            onPress={({ clickCount }) => {
              if (clickCount === 2) edit()
            }}
          >
            <Text
              class={font}
              style={{ numberOfLines: 1 }}
              tooltip={p.notes.get(p.bin, p.row) ? <Tip text={p.notes.get(p.bin, p.row)} /> : undefined}
            >
              {p.notes.get(p.bin, p.row)}
            </Text>
          </View>
          <Button
            testID={"note-" + suffix()}
            accessibilityLabel={t("editNote")}
            tooltip={<Tip text={t("editNote")} />}
            onPress={edit}
            class={
              button +
              " size-6 opacity-0 group-hover/note:opacity-100 focus-visible:opacity-100 transition-opacity duration-[120ms]"
            }
          >
            <Glyph name="edit" size={14} />
          </Button>
        </View>
      }
    >
      <View
        class="h-7 flex-row items-center rounded border border-input bg-card px-1 focus-within:border-primary"
        // Keep the native field active on pointer-down inside its clear control.
        focusable={false}
        onFocusIn={() => focused.set(true)}
        onFocusOut={() => {
          focused.set(false)
          void save()
        }}
      >
        <Input
          ref={(node) => {
            input = node
          }}
          testID={"edit-note-" + suffix()}
          accessibilityLabel={t("editNote")}
          autoFocus
          maxLength={200}
          disabled={busy()}
          value={draft()}
          onChange={({ value }) => draft.set(value)}
          onCompositionChange={(event) => composing.set(event.composing)}
          submitBehavior="submit"
          onSubmit={() => void save()}
          class="h-6 flex-1 min-w-0 text-xs text-foreground"
        />
        <If when={!!draft()}>
          <Button
            testID={"clear-note-" + suffix()}
            accessibilityLabel={t("clear")}
            disabled={busy()}
            class={button + " size-5"}
            onPress={() => {
              input?.focus()
              draft.set("")
            }}
          >
            <Glyph name="close" size={12} />
          </Button>
        </If>
      </View>
      <If when={!!error()}>
        <Text class="text-xs text-destructive">{error()}</Text>
      </If>
    </If>
  )
}
