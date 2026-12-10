import { cleanup, Scroll, signal, Text, View, windowSize } from "nsh"
import { Dialog } from "nsh/base"
import { t } from "../../lang/index"
import { Action, font, row } from "../UI/index"
import type { ServiceManagerProvider } from "./Provider"

export function Directories(p: {
  provider: NonNullable<ServiceManagerProvider["directories"]>
  close(): void
}) {
  const initial = [...p.provider.get()]
  const dirs = signal(initial),
    pending = signal(false),
    error = signal("")
  let active = true
  cleanup(() => {
    active = false
  })
  const choose = async (index?: number) => {
    if (pending()) return
    pending.set(true)
    error.set("")
    try {
      const chosen = await p.provider.choose()
      if (!active || !chosen || dirs().includes(chosen)) return
      const next = [...dirs()]
      if (index === undefined) next.push(chosen)
      else next[index] = chosen
      dirs.set(next)
    } catch (cause) {
      if (active) error.set(String(cause))
    } finally {
      if (active) pending.set(false)
    }
  }
  const save = async () => {
    if (pending()) return
    pending.set(true)
    error.set("")
    try {
      await p.provider.save(dirs())
      if (active) p.close()
    } catch (cause) {
      if (active) error.set(String(cause))
    } finally {
      if (active) pending.set(false)
    }
  }
  return (
    <Dialog
      open
      onOpenChange={(v) => {
        if (!v) p.close()
      }}
      animation="fade"
      accessibilityLabel={t("customDirs")}
      backdropClass="bg-overlay"
      class="rounded-lg border border-border bg-card p-5"
    >
      <View class="gap-3" style={{ width: Math.min(560, windowSize().width - 64) }}>
        <Text class="text-base font-semibold text-foreground">{t("customDirs")}</Text>
        <Scroll style={{ maxHeight: Math.max(80, windowSize().height - 260) }}>
          <Each of={dirs()} key={(v) => v}>
            {(dir, index) => (
              <View class={row}>
                <Text class={"select-text min-w-0 flex-1 " + font}>{dir()}</Text>
                <Action
                  label={t("serviceTable.change")}
                  disabled={pending()}
                  onPress={() => void choose(index())}
                />
                <Action
                  label={t("remove")}
                  disabled={pending()}
                  onPress={() => dirs.update((list) => list.filter((v) => v !== dir()))}
                />
              </View>
            )}
          </Each>
        </Scroll>
        <If when={!!error()}>
          <Text class="select-text text-sm text-destructive">{error()}</Text>
        </If>
        <View class="flex-row items-center gap-2">
          <Action
            label={t("add")}
            id="add-scan-directory"
            disabled={pending()}
            onPress={() => void choose()}
          />
          <View class="flex-1" />
          <Action label={t("cancel")} onPress={p.close} />
          <Action
            primary
            id="save-scan-directories"
            label={t("save")}
            disabled={
              pending() ||
              (dirs().length === initial.length && dirs().every((v, i) => v === initial[i]))
            }
            onPress={() => void save()}
          />
        </View>
      </View>
    </Dialog>
  )
}
