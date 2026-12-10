import { request } from "../bridge"
import type { VisibilityItem } from "../bridge/Wire"
import type { VisibilityStorage } from "../core/ModuleVisibility"

export const visibilityStorage: VisibilityStorage = {
  read: () => request<VisibilityItem[]>("settings.visibility"),
  write: (modules, visible) => request<VisibilityItem[]>("settings.setVisibility", { modules, visible }),
}
