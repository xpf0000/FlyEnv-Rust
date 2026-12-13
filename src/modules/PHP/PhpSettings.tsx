import { FlyEnv } from "flyenv-native"
import { CommonFields } from "../../components/Conf/CommonFields"
import type { DocumentController } from "../../core/Module/DocumentController"
import { registerMessages, t } from "../../lang"
import { defaults, edit, files, inspect, names, type Key } from "./Ini"

registerMessages("phpSetting", {
  log_errors: ["Enable error logging", "是否开启错误日志功能"],
  error_log_dir: ["Specify the PHP error log file path", "指定 PHP 错误日志的文件路径"],
  display_errors: ["Whether to output detailed error information", "是否输出详细错误信息"],
  short_open_tag: ["Short tag support", "短标签支持"],
  file_uploads: ["Is it allowed to upload files", "是否允许上传文件"],
  fix_pathinfo: ["Is it enable pathinfo", "是否开启pathinfo"],
  max_execution_time: ["Maximum script runtime", "最大脚本运行时间"],
  max_input_time: ["Maximum input time", "最大输入时间"],
  memory_limit: ["Script memory limit", "脚本内存限制"],
  post_max_size: ["Maximum size of POST data", "POST数据最大尺寸"],
  upload_max_filesize: ["Maximum size allowed for uploading files", "允许上传文件的最大尺寸"],
  max_file_uploads: ["Maximum number of files allowed to be uploaded simultaneously", "允许同时上传文件的最大数量"],
  default_socket_timeout: ["Socket timeout", "Socket超时时间"],
  error_reporting: ["error reporting level", "错误级别"],
  timezone: ["Timezone", "时区"],
  certificate: ["CA certificate file for {setting}. Default path is {path}", "{setting} 的 CA 证书文件，默认路径为 {path}"],
})

const options = (...values: string[]) => values.map(value => ({ value, title: value }))
const toggle = options("Off", "On")
const choices = {
  log_errors: toggle, display_errors: toggle, short_open_tag: toggle, file_uploads: toggle,
  "cgi.fix_pathinfo": options("0", "1"),
}

export function PhpSettings(p: {
  document: DocumentController
  setValid(valid: boolean): void
  ca: string
  choose?(current: string): Promise<string | null>
}) {
  const hint = (key: Key) => {
    if (key === "openssl.cafile" || key === "curl.cainfo")
      return t("phpSetting.certificate", { setting: key, path: p.ca })
    const name = key === "error_log" ? "error_log_dir" : key.split(".").pop()
    return t("phpSetting." + name)
  }
  return <CommonFields drawer document={p.document} setValid={p.setValid}
    names={names} defaults={defaults(p.ca)} inspect={inspect} edit={edit} hint={hint}
    choices={choices} file={{ names: files, choose: current => p.choose ? p.choose(current) : FlyEnv.chooseConfigPath(current) }} />
}
