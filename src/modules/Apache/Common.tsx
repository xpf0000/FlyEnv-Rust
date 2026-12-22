import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { registerMessages, t } from "../../lang"
import { defaults, edit, inspect, names } from "./Directives"

registerMessages("apache", {
  missing: ["No config file found, please reselect the version", "未找到配置文件, 请重新选择版本"],
  importLegacy: ["Merge Apache settings?", "合并 Apache 配置？"],
  merge: ["Only the listed global settings will replace values in this draft. Listen, LogLevel and all other settings stay unchanged. The source file will be left intact.", "仅将下列全局设置合并到当前草稿。保留原有监听、日志级别和其他配置，源文件保持不变。"],
  ambiguous: ["No unambiguous global Apache settings to import. Check the directives and section boundaries.", "无法提取明确的 Apache 全局设置，请检查指令与区块边界。"],
  exited: ["Apache stopped unexpectedly", "Apache 意外退出"],
  Timeout: ["Seconds to wait for I/O.", "等待读写操作的秒数。"],
  KeepAlive: ["Allow multiple requests on one connection.", "允许在同一连接上处理多个请求。"],
  KeepAliveTimeout: ["Seconds to wait for the next request.", "等待下一次请求的秒数。"],
  MaxKeepAliveRequests: ["Requests per connection. Use 0 for unlimited.", "每个连接的请求上限，0 表示不限制。"],
  LimitRequestBody: ["Maximum request body in bytes. Use 0 for unlimited.", "请求体大小上限，单位为字节，0 表示不限制。"],
})

export function Common(p: { document: DocumentController; setValid(valid: boolean): void }) {
  return <CommonFields userFile document={p.document} setValid={p.setValid} names={names} defaults={defaults}
    inspect={inspect} edit={edit} hint={name => t("apache." + name)}
    choices={{KeepAlive: ["Off", "On"].map(value => ({value, title: value}))}} />
}
