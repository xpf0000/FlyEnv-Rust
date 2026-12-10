import { request } from "../bridge"
import type { ModuleStartup, OnboardingCompletion, VisibilityItem } from "../bridge/Wire"
import type { VisibilityStorage } from "../core/ModuleVisibility"

export const visibilityStorage: VisibilityStorage = {
  read: () => request<ModuleStartup>("settings.moduleStartup"),
  complete: visibility => request<OnboardingCompletion>("settings.completeOnboarding", { onboardingVersion: 1, visibility }),
  write: (modules, visible, onboardingVersion) => request<VisibilityItem[]>("settings.setVisibility", { modules, visible, onboardingVersion }),
}
