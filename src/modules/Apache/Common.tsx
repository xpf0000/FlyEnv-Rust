import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { registerMessages, t } from "../../lang"
import { defaults, edit, inspect, names } from "./Directives"

registerMessages("apache", {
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
