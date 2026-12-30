import { cleanup, signal } from "nsh"
import { FlyEnv } from "flyenv-native"
import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { t } from "../../lang"
import { edit, inspect } from "./Directives"
import { choices, defaults, fields, groups, names, paths } from "./Fields"
import "./Hints"

// Config.vue watches all fields with a single 500 ms debounce. Keep their
// immediate display separate from the code editor and its saved revision.
export function commonDraft(document: DocumentController) {
  const pending = signal<{ session: object; base: string; text: string } | null>(null)
  let timer: ReturnType<typeof setTimeout> | undefined
  const current = () => {
    const edit = pending()
    return edit && edit.session === document.editSession() && edit.base === document.draft() ? edit : null
  }
  const flush = () => {
    if (timer !== undefined) clearTimeout(timer)
    timer = undefined
    const edit = current()
    pending.set(null)
    if (edit) document.draft.set(edit.text)
  }
  const draft = Object.assign(() => current()?.text ?? document.draft(), {
    set(text: string) {
      pending.set({ session: document.editSession(), base: document.draft(), text })
      if (timer !== undefined) clearTimeout(timer)
      timer = setTimeout(flush, 500)
    },
  })
  cleanup(flush)
  return { draft, loading: document.loading, editSession: document.editSession, flush }
}

export function Common(p: { document: ReturnType<typeof commonDraft>; setValid(valid: boolean): void }) {
  return <CommonFields<string> userFile blankPlaceholder trimInput insetForm document={p.document} setValid={p.setValid}
    names={names} groups={groups} defaults={defaults} inspect={inspect} edit={edit}
    hint={name => t("meilisearchFields." + name)} choices={choices} masked="master_key"
    file={{ names: paths, choose: (before, name) => fields[name]?.picker === "directory"
      ? FlyEnv.chooseConfigDirectory(before, true) : FlyEnv.chooseConfigPath(before, true) }} />
}
