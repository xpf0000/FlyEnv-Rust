import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { registerMessages, t } from "../../lang"

registerMessages("ollamaConfig", {
  OLLAMA_DEBUG: ["Show additional debug information (e.g. OLLAMA_DEBUG=1)", "显示其他调试信息（示例: OLLAMA_BUG=1）"],
  OLLAMA_KEEP_ALIVE: ["The duration that models stay loaded in memory (default \"5m\")", "模型在内存中保持加载的持续时间（默认为\"5m\"）"],
  OLLAMA_MAX_LOADED_MODELS: ["Maximum number of loaded models per GPU", "每个GPU加载的最大模型数"],
  OLLAMA_MAX_QUEUE: ["Maximum number of queued requests", "排队请求的最大数量"],
  OLLAMA_MODELS: ["The path to the models directory", "模型目录的路径"],
  OLLAMA_NUM_PARALLEL: ["Maximum number of parallel requests", "最大并行请求数"],
  OLLAMA_NOPRUNE: ["Do not prune model blobs on startup", "不要在启动时修剪模型blob"],
  OLLAMA_ORIGINS: ["A comma separated list of allowed origins", "一个以逗号分隔的允许来源列表"],
  OLLAMA_SCHED_SPREAD: ["Always schedule model across all GPUs", "始终跨所有GPU调度模型"],
  OLLAMA_FLASH_ATTENTION: ["Enabled flash attention", "启用闪光注意力"],
  OLLAMA_KV_CACHE_TYPE: ["Quantization type for the K/V cache (default: f16)", "K/V缓存的量化类型（默认值: f16）"],
  OLLAMA_LLM_LIBRARY: ["Set LLM library to bypass autodetection", "将LLM库设置为绕过自动检测"],
  OLLAMA_GPU_OVERHEAD: ["Reserve a portion of VRAM per GPU (bytes)", "为每个GPU保留一部分VRAM（字节）"],
  OLLAMA_LOAD_TIMEOUT: ["How long to allow model loads to stall before giving up (default \"5m\")", "在放弃之前允许模型负载停滞多长时间（默认为\"5m\"）"],
})

const defaults = {
  "OLLAMA_DEBUG": "",
  "OLLAMA_KEEP_ALIVE": "5m",
  "OLLAMA_MAX_LOADED_MODELS": "",
  "OLLAMA_MAX_QUEUE": "",
  "OLLAMA_MODELS": "",
  "OLLAMA_NUM_PARALLEL": "",
  "OLLAMA_NOPRUNE": "",
  "OLLAMA_ORIGINS": "",
  "OLLAMA_SCHED_SPREAD": "",
  "OLLAMA_FLASH_ATTENTION": "",
  "OLLAMA_KV_CACHE_TYPE": "f16",
  "OLLAMA_LLM_LIBRARY": "",
  "OLLAMA_GPU_OVERHEAD": "",
  "OLLAMA_LOAD_TIMEOUT": "5m"
}

type Name = keyof typeof defaults
const names = Object.keys(defaults) as Name[]
function inspect(text: string) {
  const entries = new Map<Name, { value: string; complex: boolean }>()
  for (const line of text.split(/\r?\n/)) {
    const value = line.trim()
    const index = value.indexOf("=")
    if (index === -1) continue
    const key = value.slice(0, index) as Name
    if (names.includes(key)) entries.set(key, { value: value.slice(index + 1), complex: false })
  }
  return { entries }
}

function edit(text: string, name: Name, value: string | null) {
  if (value != null && /[\r\n\0]/.test(value)) return text
  const newline = text.includes("\r\n") ? "\r\n" : "\n"
  const lines = text.split(newline)
  let found = false
  const updated = lines.flatMap(line => {
    if (!line.trimStart().startsWith(name + "=")) return [line]
    found = true
    return value === null ? [] : [name + "=" + value]
  })
  if (value !== null && !found) updated.unshift(name + "=" + value)
  return updated.join(newline)
}

export function Common(p: { document: DocumentController; setValid(valid: boolean): void }) {
  return <CommonFields<Name> userFile blankPlaceholder document={p.document} setValid={p.setValid}
    names={names} defaults={defaults} inspect={inspect} edit={edit} hint={key => t("ollamaConfig." + key)} />
}
