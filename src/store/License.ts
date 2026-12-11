import { FlyEnv } from "flyenv-native"
import { request, type LicenseStatus } from "../bridge"

export const readLicense = () => request<LicenseStatus>("settings.licenseStatus")
export const activateOfflineLicense = (code: string) =>
  request<LicenseStatus>("settings.activateOfflineLicense", { code })
export const hasActiveLicense = async () => await readLicense() === "active"

/** The picker and the source document stay in Rust. A canceled picker returns no status. */
export async function importLegacyLicense(): Promise<LicenseStatus | undefined> {
  const result = await FlyEnv.importLegacyLicense()
  return result == null ? undefined : JSON.parse(result) as LicenseStatus
}
