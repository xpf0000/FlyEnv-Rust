import type { ModuleDefinition } from "../../core/AppModules"

export const redisNavigation: ModuleDefinition = {
  typeFlag: "redis",
  moduleType: "cacheAndQueue",
  label: { en: "Redis", zh: "Redis" },
  icon: "redis",
  asideIndex: 2,
  isService: true,
  isTray: true,
}
