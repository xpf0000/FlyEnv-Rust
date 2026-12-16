// FlyEnv c39c72d plugins/command-shortcuts/render/FolderCard.vue
import { Image, reduceMotion, Scroll, Text, View } from "nsh"
import { Button } from "nsh/base"
import { button, Tip } from "../../../components/UI"
import { icon } from "../../../components/UI/icons"
import Delete from "../../../../assets/icons/element-plus/Delete.svg"
import Edit from "../../../../assets/icons/element-plus/Edit.svg"
import Plus from "../../../../assets/icons/element-plus/Plus.svg"
import VideoPlay from "../../../../assets/icons/element-plus/VideoPlay.svg"
import Terminal from "../../../../assets/icons/terminal.svg"
import type { CommandFolder, PresetCommand } from "../shared"
import { ShortcutsT as T } from "./lang"
import { CommandShortcutsManager as manager } from "./manager"
import { FolderAvatar } from "./FolderAvatar"
import { DragHandle, reorderGroup, type Group } from "./Reorder"

function Action(p: {
  id: string
  label: string
  image: typeof Edit
  tone?: "success" | "danger"
  busy?: boolean
  disabled: boolean
  press: () => void
}) {
  const background = () => p.tone === "success"
    ? "border-success/40 bg-[#f0f9eb] dark:bg-success/10 hover:bg-success"
    : p.tone === "danger"
      ? "border-destructive/40 bg-[#fef0f0] dark:bg-destructive/10 hover:bg-destructive"
      : "border-border bg-card hover:bg-accent"
  const tint = () => p.tone === "success" ? "tint-success group-hover:tint-white"
    : p.tone === "danger" ? "tint-destructive group-hover:tint-white" : "tint-foreground group-hover:tint-primary"
  return <Button testID={"shortcuts-" + p.id} tooltip={<Tip text={p.label} fileTool />}
    accessibilityLabel={p.label} disabled={p.disabled || !!p.busy} onPress={p.press}
    class={"group size-6 shrink-0 rounded-full border items-center justify-center disabled:opacity-50 " + background()}>
    <Image src={p.busy ? icon("Loading") : p.image}
      class={"size-3 " + tint() + (p.busy && !reduceMotion() ? " animate-spin" : "")} />
  </Button>
}

export function FolderCard(p: {
  folder: CommandFolder
  group: Group
  width: number
  disabled: boolean
  dragging: (active: boolean) => void
  editFolder: (folder: CommandFolder) => void
  editCommand: (folder: CommandFolder, preset?: PresetCommand) => void
  remove: (folder: CommandFolder, preset?: PresetCommand) => void
}) {
  const commands = reorderGroup({
    items: () => p.folder.commands,
    disabled: () => p.disabled,
    dragging: active => p.dragging(active),
    save: ids => manager.reorderCommands(p.folder.id, ids),
  })
  return <View testID={"shortcuts-folder-" + p.folder.id} style={{ width: p.width }}
    class={"h-[432px] shrink-0 min-w-0 rounded border border-border bg-card hover:shadow-md " +
      (p.group.active() === p.folder.id ? "opacity-[0.35]" : "")}>
    <View class="h-[73px] shrink-0 border-b border-border flex-row min-w-0 items-center gap-2 p-3">
      <If when={manager.folders.length > 1}>
        <DragHandle group={p.group} folder id={p.folder.id} />
      </If>
      <FolderAvatar id={p.folder.id} name={p.folder.name} />
      <View class="min-w-0 flex-1">
        <Text class="text-base leading-6 font-bold text-foreground" style={{ numberOfLines: 1 }}
          tooltip={<Tip text={p.folder.name} fileTool />}>{p.folder.name}</Text>
        <Button testID={"shortcuts-path-" + p.folder.id} class="mt-1 items-start h-4"
          tooltip={<Tip text={p.folder.path} fileTool />} accessibilityLabel={p.folder.path}
          disabled={p.disabled || manager.isOpeningPath(p.folder.id)}
          onPress={() => void manager.openFolderPath(p.folder.id)}>
          <Text class="text-xs leading-4 text-[#eab308]" style={{ numberOfLines: 1 }}>{p.folder.path}</Text>
        </Button>
      </View>
    </View>
    <View class="p-5">
      <If when={p.folder.commands.length > 0} else={
        <View class="h-[248px] flex-row items-center">
          <Text class="text-sm text-[#a1a1aa]">{T("noCommands")}</Text>
        </View>
      }>
        <Scroll testID={"shortcuts-commands-" + p.folder.id} class="h-[248px]" ref={commands.ref}
          onScroll={e => commands.scrolled(e.offset.y)}>
          <View class="gap-2 pr-2">
            <Each of={commands.items()} key={item => item.id}>{preset =>
              <View testID={"shortcuts-command-" + preset().id}
                class={"flex-row h-14 items-center justify-between gap-2 rounded border border-[#e4e4e7] px-3 py-2 dark:border-[#3f3f46] " +
                  (commands.active() === preset().id ? "opacity-[0.35]" : "")}>
                <If when={p.folder.commands.length > 1}>
                  <DragHandle group={commands} id={preset().id} />
                </If>
                <View class="min-w-0 flex-1">
                  <Text class="text-sm leading-5 font-medium text-foreground" style={{ numberOfLines: 1 }}
                    tooltip={<Tip text={preset().description} fileTool />}>{preset().description}</Text>
                  <Text class="mt-1 text-xs leading-4 text-[#71717a] font-mono" style={{ numberOfLines: 1 }}
                    tooltip={<Tip text={preset().command} fileTool />}>{preset().command.replace(/\s+/g, " ")}</Text>
                </View>
                <View class="flex-row shrink-0 items-center gap-1">
                  <Action id={"run-" + preset().id} label={T("run")} image={VideoPlay} tone="success"
                    disabled={p.disabled} busy={manager.isOpening(preset().id)}
                    press={() => void manager.run(p.folder.id, preset().id)} />
                  <Action id={"edit-command-" + preset().id} label={T("editCommand")} image={Edit}
                    disabled={p.disabled} press={() => p.editCommand(p.folder, preset())} />
                  <Action id={"delete-command-" + preset().id} label={T("delete")} image={Delete} tone="danger"
                    disabled={p.disabled} press={() => p.remove(p.folder, preset())} />
                </View>
              </View>
            }</Each>
          </View>
        </Scroll>
      </If>
    </View>
    <View class="h-[69px] border-t border-border flex-row items-center justify-between px-5">
      <Button testID={"shortcuts-add-command-" + p.folder.id} disabled={p.disabled}
        class={button + " flex-row gap-1 px-1"} onPress={() => p.editCommand(p.folder)}>
        <Image src={Plus} class="size-3.5 tint-primary" />
        <Text class="text-sm text-primary">{T("addCommand")}</Text>
      </Button>
      <View class="flex-row shrink-0 items-center gap-5">
        <Action id={"terminal-" + p.folder.id} label={T("openTerminal")} image={Terminal}
          disabled={p.disabled} busy={manager.isOpening(p.folder.id)}
          press={() => void manager.openFolderTerminal(p.folder.id)} />
        <Action id={"edit-folder-" + p.folder.id} label={T("editFolder")} image={Edit}
          disabled={p.disabled} press={() => p.editFolder(p.folder)} />
        <Action id={"delete-folder-" + p.folder.id} label={T("deleteFolder")} image={Delete} tone="danger"
          disabled={p.disabled} press={() => p.remove(p.folder)} />
      </View>
    </View>
  </View>
}
