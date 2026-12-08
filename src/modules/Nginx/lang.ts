import { registerMessages } from "../../lang/index"

const messages = {
  invalidConfig: ["Nginx reported an error.", "Nginx 报告了错误。"],
  noVersion: ["No installed Nginx version found.", "未发现已安装的 Nginx 版本。"],
  confirmRemove: [
    "Uninstall Nginx {version} from the PoC installation directory?",
    "从验证版的安装目录卸载 Nginx {version}？",
  ],
  commonHint: [
    "Changes apply to directives in the http block. Save to write the file.",
    "修改作用于 http 块中的指令，保存后写入文件。",
  ],
  noHttp: ["No http block found.", "未找到 http 配置块。"],
  group: ["Start or stop the selected Nginx service", "启停选中的 Nginx 服务"],
} as const

registerMessages("nginx", messages, Object.keys(messages))
