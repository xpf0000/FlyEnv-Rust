import { locale, registerMessages } from "../../../lang"
import { createKafkaT } from "../lang"

export const KafkaT = createKafkaT(locale)

registerMessages("kafka", {
  delAlertTitle: ["Warning", "温馨提示"],
  delAlertContent: ["Confirm the deletion?", "确认删除?"],
  confirm: ["OK", "确定"],
  delete: ["Delete", "删除"],
  noData: ["No Data", "暂无数据"],
  cleanup: ["Kafka was removed. Some files remain.", "已移除 Kafka，仍有部分文件需要清理。"],
})

// The host sends a stable code and the dynamic argument alone. Keep the
// original error code so shared service handling can still classify failures.
export function kafkaError(cause: unknown) {
  if (!(cause instanceof Error) || !("code" in cause)) return cause
  const { code, message } = cause
  const min = 17
  const localize = (text: string) => Object.assign(new Error(text), { code })
  switch (code) {
    case "javaBindRequired": return localize(KafkaT(code, { min }))
    case "javaMajorUnsupported":
    case "javaVersionTooOld": return localize(KafkaT(code, { min, major: message }))
    case "javaBinNotFound": return localize(KafkaT(code, { bin: message }))
    case "brokerUnavailable": return localize(KafkaT(code, { server: message }))
    case "kraftUuidFailed":
    case "kraftFormatFailed": return localize(KafkaT(code, { error: message }))
    case "javaRuntimeRequired":
    case "kraftUuidEmpty":
    case "topicTimeout": return localize(KafkaT(code))
    default: return cause
  }
}
