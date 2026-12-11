import { cleanup, platform, Scroll, signal, Text, View } from "nsh"
import { Input } from "nsh/base"
import type { LicenseStatus } from "../../bridge"
import { Action, font, outline, panel, row } from "../../components/UI"
import { t } from "../../lang"
import { activateOfflineLicense, importLegacyLicense, readLicense } from "../../store/License"

const tr = (key: string) => t("setup." + key)

export function License() {
  const status = signal<LicenseStatus | undefined>(undefined)
  const code = signal("")
  const busy = signal(false)
  const error = signal("")
  let open = true
  cleanup(() => { open = false; code.set("") })

  const load = async () => {
    if (busy()) return
    busy.set(true)
    error.set("")
    try {
      const value = await readLicense()
      if (open) status.set(value)
    } catch {
      if (open) {
        status.set(undefined)
        error.set(tr("licenseReadFailed"))
      }
    } finally {
      if (open) busy.set(false)
    }
  }

  const submit = async (source: "code" | "file") => {
    const manual = source === "code"
    if (busy() || (manual && !code().trim())) return
    const candidate = manual ? code() : ""
    if (manual) code.set("")
    busy.set(true)
    try {
      const value = manual ? await activateOfflineLicense(candidate) : await importLegacyLicense()
      if (!open || !value) return
      if (value === "active") {
        status.set(value)
        error.set("")
      } else if (value === "inactive") {
        error.set(tr(manual ? "invalid" : "licenseImportEmpty"))
      } else {
        error.set(tr(value))
      }
    } catch {
      if (open) error.set(tr(manual ? "licenseSaveFailed" : "licenseImportFailed"))
    } finally {
      if (open) busy.set(false)
    }
  }

  const statusLabel = () => {
    const current = status()
    return current ? tr(current) : busy() ? t("loading") : tr("licenseUnknown")
  }

  void load()
  return (
    <View class={panel}>
      <Scroll class="flex-1">
        <View class="gap-3 p-4">
          <View class={outline + " gap-3 p-4"}>
            <View class={row + " justify-between"}>
              <Text class="text-base font-semibold text-foreground">{tr("licenseCurrent")}</Text>
              <Action id="license-refresh" label={t("refresh")} disabled={busy()} onPress={() => void load()} />
            </View>
            <Text testID="license-status" accessibilityLiveRegion="polite" class={font}>
              {statusLabel()}
            </Text>
          </View>
          <View class={outline + " gap-3 p-4"}>
            <Text class="text-base font-semibold text-foreground">{tr("licenseOffline")}</Text>
            <Text class={font}>{tr("licenseCode")}</Text>
            <Input testID="license-code" accessibilityLabel={tr("licenseCode")} masked
              autoCapitalize="none" autoCorrect={false} maxLength={4096}
              class="h-8 rounded border border-input bg-background px-2 text-sm text-foreground"
              value={code()} onChange={({ value }) => code.set(value)} onSubmit={() => void submit("code")} />
            <View class={row}>
              <Action id="license-activate" label={tr("licenseActivate")} primary disabled={busy() || !code().trim()}
                onPress={() => void submit("code")} />
              <If when={platform.os === "macos" || platform.os === "linux"}>
                <Action id="license-import" label={tr("licenseImport")} disabled={busy()} onPress={() => void submit("file")} />
              </If>
            </View>
            <If when={!!error()}>
              <Text testID="license-error" class="text-sm text-destructive" accessibilityLiveRegion="assertive">{error()}</Text>
            </If>
          </View>
        </View>
      </Scroll>
    </View>
  )
}
