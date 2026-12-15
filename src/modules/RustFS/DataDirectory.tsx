import { FlyEnv } from "flyenv-native"
import { signal, Text, View } from "nsh"
import { Button } from "nsh/base"
import type { Installation } from "../../bridge"
import type { ModuleClient } from "../../bridge/ModuleClient"
import { button, font, Glyph, Tip } from "../../components/UI"
import { fail } from "../../core/Notification"
import { t } from "../../lang"
import type { Operations } from "./Wire"

export function createDataDirectory(client: ModuleClient<Installation, Operations>,
  current: () => boolean, selected: () => string) {
  const paths = signal<ReadonlyMap<string, string | null>>(new Map())
  const choosing = signal("")
  const revisions = new Map<string, number>()
  const update = (bin: string, path: string | null) => paths.set(new Map(paths()).set(bin, path))
  const nextRevision = (bin: string) => {
    const revision = (revisions.get(bin) ?? 0) + 1
    revisions.set(bin, revision)
    return revision
  }
  const load = async (bin: string) => {
    if (!bin || choosing() === bin) return
    const revision = nextRevision(bin)
    try {
      const value = await client.specific("getDataDir", { bin })
      if (current() && revisions.get(bin) === revision) update(bin, value)
    } catch (error) {
      if (current() && revisions.get(bin) === revision) {
        if (!paths().has(bin)) update(bin, null)
        if (selected() === bin) fail(error)
      }
    }
  }
  const choose = async (bin: string) => {
    if (!bin || choosing()) return
    choosing.set(bin)
    try {
      const resolved = await FlyEnv.chooseServiceDataDirectory("rustfs", bin)
      if (resolved && current()) {
        nextRevision(bin)
        update(bin, resolved)
      }
    } catch (error) {
      if (current()) fail(error)
    } finally {
      if (current()) {
        choosing.set("")
        if (selected() === bin && !paths().has(bin)) void load(bin)
      }
    }
  }
  const reveal = (bin: string) => {
    if (paths().get(bin)) void FlyEnv.openServiceDataDirectory("rustfs", bin).catch(fail)
  }

  function Directory(p: { bin: string }) {
    const bin = p.bin
    void load(bin)
    const path = () => paths().get(bin) ?? ""
    const label = () => path() || t(!bin ? "rustfs.chooseVersion" : paths().has(bin) ? "unavailable" : "loading")
    return <View class="flex-row min-w-0 shrink items-center gap-1 -ml-2 pl-4 pr-2">
      <Text class={font + " shrink-0"}>{t("rustfs.directory")}:</Text>
      <Button testID="rustfs-data-dir" class="min-w-0 shrink rounded focus-visible:ring-2 focus-visible:ring-ring"
        disabled={!path()} accessibilityLabel={label()} tooltip={<Tip text={label()} />}
        onPress={() => reveal(bin)}>
        <Text class={font + " hover:text-warning"} style={{ numberOfLines: 1, textOverflow: "ellipsis" }}>
          {label()}
        </Text>
      </Button>
      <Button testID="rustfs-edit-dir" class={button + " size-5 shrink-0"}
        accessibilityLabel={t("rustfs.chooseDirectory")} tooltip={<Tip text={t("rustfs.chooseDirectory")} />}
        disabled={!bin || !!choosing()} onPress={() => void choose(bin)}>
        <Glyph name="Edit" size={14} />
      </Button>
    </View>
  }

  return {
    view: () => <Each of={[selected()]} key={bin => bin}>{bin => <Directory bin={bin()} />}</Each>,
    busy: () => !!choosing(),
  }
}
