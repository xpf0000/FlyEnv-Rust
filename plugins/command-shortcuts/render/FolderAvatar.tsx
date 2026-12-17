// FlyEnv c39c72d plugins/command-shortcuts/render/FolderAvatar.vue
import { Text, View } from "nsh"
import { folderGradient, folderInitial } from "./avatar"

export function FolderAvatar(p: { id: string; name: string }) {
  return <View class="size-12 rounded-lg shrink-0 items-center justify-center shadow-sm"
    style={{ backgroundImage: folderGradient(p.id) }}>
    <Text class="text-white text-xl font-bold">{folderInitial(p.name)}</Text>
  </View>
}
