import { registerMessages } from "../../lang/index"

const messages = {
  invalidConfig: ["Nginx reported an error.", "Nginx 报告了错误。"],
  noVersion: ["No installed Nginx version found.", "未发现已安装的 Nginx 版本。"],
  confirmRemove: [
    "Uninstall Nginx {version} from the PoC installation directory?",
    "从验证版的安装目录卸载 Nginx {version}？",
  ],
  tip_gzip: ["Is enable GZIP compression transmission", "是否开启GZIP压缩传输"],
  tip_gzip_min_length: ["Minimum compressed file", "最小压缩文件"],
  tip_gzip_comp_level: ["compressibility", "压缩率"],
  tip_client_max_body_size: ["Maximum upload file size", "最大上传文件"],
  tip_server_names_hash_max_size: ["Hash table max size for server name", "服务器名字的hash表大小最大值"],
  tip_server_names_hash_bucket_size: ["Hash table size for server name", "服务器名字的hash表大小"],
  tip_client_header_buffer_size: ["Client request header buffer size", "客户端请求头buffer大小"],
  tip_client_body_buffer_size: ["Request body buffer size", "请求主体缓冲区"],
  tip_keepalive_timeout: ["Keep-alive timeout in seconds", "保持连接的超时时间（秒）"],
  commonInvalid: ["Enter a value or use Code for complex directives.", "请输入配置值，复杂指令请在源码中编辑。"],
  commonReadOnly: ["Edit this configuration in Code.", "请在源码中编辑此配置。"],
  group: ["Start or stop the selected Nginx service", "启停选中的 Nginx 服务"],
} as const

registerMessages("nginx", messages, Object.keys(messages))
