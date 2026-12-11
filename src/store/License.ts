import { request, type LicenseStatus } from "../bridge"

export const readLicense = () => request<LicenseStatus>("settings.licenseStatus")
export const activateOfflineLicense = (code: string) =>
  request<LicenseStatus>("settings.activateOfflineLicense", { code })
export const hasActiveLicense = async () => await readLicense() === "active"
