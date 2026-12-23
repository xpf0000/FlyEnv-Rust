import { nginx, type Installation } from "./Api"
import type { ServiceManagerProvider } from "../../components/ServiceManager/Provider"
import {
  ensureProfile,
  refreshAfterChange,
  fetching,
  installations,
  staleInstallations,
  scanError,
  issues,
  profile,
  saveDirs,
  saveNote,
  scan,
  selected,
  selectVersion,
  service,
  serviceAction,
  serviceBusy,
} from "./Store"

export const installedProvider: ServiceManagerProvider<Installation> = {
  name: "Nginx",
  fetching,
  installations,
  staleInstallations,
  scanError,
  issues,
  scan,
  selected,
  selectVersion,
  openInstallation: nginx.openInstallation,
  moduleId: "nginx",
  environment: true,
  aliases: true,
  service: {
    status: service,
    busy: serviceBusy,
    canSwitchVersion: true,
    run: (action, bin) => serviceAction(action, bin, action === "stop" && !!bin),
  },
  notes: { get: (bin) => profile().notes[bin] || "", save: saveNote },
  directories: { load: ensureProfile, refresh: refreshAfterChange, choose: nginx.chooseScanDirectory, get: () => profile().dirs, save: saveDirs },
  extraDetails: (item) => [
    ["config", item.configPath],
    ["accessPath", item.accessLog],
    ["errorPath", item.errorLog],
  ],
}
