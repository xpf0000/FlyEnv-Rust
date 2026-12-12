import { cleanup, signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import { FlyEnv } from "flyenv-native"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import { Glyph } from "../UI"
import { Block, Browse, FormInput, label } from "./ProjectFields"
import type { ProjectFile } from "./Wire"

export function FileEntries(p: {
  composition: (value: boolean) => void
  id: string
  root: string
  moduleId: string
  kind: "configPath" | "logPath"
  files: ProjectFile[]
  set: (items: ProjectFile[]) => void
  disabled: boolean
}) {
  const replace = (index: number, patch: Partial<ProjectFile>) =>
    p.set(p.files.map((file, i) => (i === index ? { ...file, ...patch } : file)))
  let active = true
  const choosing = signal(false)
  cleanup(() => { active = false })
  const pick = async (index: number) => {
    const before = p.files[index], project = p.root
    if (!project || !before || choosing() || p.disabled) return
    choosing.set(true)
    try {
      const file = await FlyEnv.chooseProjectFile(p.moduleId, project, p.kind)
      if (active && file && !p.disabled && p.root === project && p.files[index] === before) {
        replace(index, { ...file, name: before.name.trim() || file.path.split("/").pop() || "" })
      }
    } catch (error) {
      if (active) fail(error)
    } finally {
      if (active) choosing.set(false)
    }
  }
  return (
    <Block title={label(p.kind)} action={
      <Button testID={p.id + "-add"} accessibilityLabel={label("addFile")}
        class="h-6 w-5 items-center justify-center" disabled={p.disabled}
        onPress={() => p.set([...p.files, { name: "", path: "" }])}>
        <Text class="text-lg text-foreground">＋</Text>
      </Button>
    }>
      <View class="gap-4">
        <If when={!p.files.length}>
          <Text class="self-center text-base text-foreground">{label("none")}</Text>
        </If>
        <Each of={p.files.map((_, i) => i)} key={(i) => i}>
          {(index) => (
            <View class="flex-row items-end">
              <View class="w-[120px] mr-3">
                <FormInput composition={p.composition} id={p.id + "-name-" + index()} placeholder={label("name")} small
                  value={p.files[index()]?.name ?? ""} disabled={p.disabled} change={(name) => replace(index(), { name })} />
              </View>
              <View class="flex-1 min-w-0">
                <FormInput composition={p.composition} id={p.id + "-path-" + index()} placeholder={label("path")} small
                  value={p.files[index()]?.path ?? ""} disabled={p.disabled}
                  change={(path) => replace(index(), { path, selection: undefined })} />
              </View>
              <Browse id={p.id + "-choose-" + index()} disabled={p.disabled || choosing() || !p.root}
                choose={() => void pick(index())} />
              <Button testID={p.id + "-remove-" + index()} accessibilityLabel={t("remove")}
                class="ml-2 size-[19px] items-center justify-center" disabled={p.disabled}
                onPress={() => p.set(p.files.filter((_, i) => i !== index()))}>
                <Glyph name="trash" size={17} />
              </Button>
            </View>
          )}
        </Each>
      </View>
    </Block>
  )
}
