// FlyEnv c39c72d plugins/command-shortcuts/render/CommandDialog.vue
import { cleanup, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { CommandFolder, PresetCommand } from "../shared"
import { ShortcutsT as T } from "./lang"
import { CommandShortcutsManager as manager } from "./manager"
import { FolderAvatar } from "./FolderAvatar"
import { DialogForm, FormField, requiredField } from "./DialogForm"

export function CommandDialog(p: { folder: CommandFolder; preset?: PresetCommand; onClose(): void }) {
  const description = requiredField(p.preset?.description)
  const command = requiredField(p.preset?.command)
  let mounted = true
  cleanup(() => { mounted = false })

  async function save() {
    if (manager.saving) return
    const validDescription = description.validate()
    const validCommand = command.validate()
    if (!validDescription || !validCommand) return
    const saved = await manager.saveCommand(p.folder.id, {
      description: description.value(), command: command.value()
    }, p.preset?.id)
    if (saved && mounted) p.onClose()
  }
  const submit = () => void save()
  return <DialogForm kind="command" title={T(p.preset ? "editCommand" : "addCommand")} onClose={p.onClose} submit={submit}>
    <View>
      <View class="mb-4 flex-row min-w-0 items-center gap-3">
        <FolderAvatar id={p.folder.id} name={p.folder.name} />
        <View class="min-w-0 flex-1">
          <Text class="font-medium text-sm leading-[22px] text-dialog-foreground">{p.folder.name}</Text>
          <Button testID="shortcuts-command-path" class="w-full items-start focus-visible:outline"
            disabled={manager.isOpeningPath(p.folder.id)} onPress={() => void manager.openFolderPath(p.folder.id)}>
            <Text class="text-sm leading-5 text-left text-yellow-500">{p.folder.path}</Text>
          </Button>
        </View>
      </View>
      <FormField name="description" field={description} submit={submit} />
      <FormField name="command" field={command} submit={submit} />
    </View>
  </DialogForm>
}
