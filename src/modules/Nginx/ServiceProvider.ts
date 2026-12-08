import type { Installation } from "./Api"
import type { ServiceManagerProvider } from "../../components/ServiceManager/Provider"
import {
  fetching,
  installations,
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
  scan,
  selected,
  selectVersion,
  service: { status: service, busy: serviceBusy, run: serviceAction },
  notes: { get: (bin) => profile().notes[bin] || "", save: saveNote },
  directories: { get: () => profile().dirs, save: saveDirs },
  extraDetails: (item) => [
    ["config", item.configPath],
    ["accessPath", item.accessLog],
    ["errorPath", item.errorLog],
  ],
}
