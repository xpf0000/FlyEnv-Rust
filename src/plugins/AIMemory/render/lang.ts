import en from "../lang/en"
import zh from "../lang/zh"
import { registerMessages, t } from "../../../lang"

const chinese: Record<string, string> = zh
registerMessages("memory", Object.fromEntries(Object.entries(en).map(([key, value]) => [key, [value, chinese[key]]])))
export const MemoryT = (key: string) => t("memory." + (Object.hasOwn(en, key) ? key : "operation_failed"))
