import { registerMessages, t } from "../../lang"

registerMessages("sites", {
  title: ["Site", "站点"],
  add: ["Add site", "添加站点"],
  edit: ["Edit site", "编辑站点"],
  editAction: ["Edit", "编辑"],
  remove: ["Remove site", "移除站点"],
  search: ["Search sites", "搜索站点"],
  empty: ["No sites", "暂无站点"],
  noMatch: ["No matching sites", "没有匹配的站点"],
  name: ["Hostname", "域名"],
  aliases: ["Aliases", "别名"],
  root: ["Site directory", "站点目录"],
  choose: ["Choose directory", "选择目录"],
  httpPort: ["HTTP port", "HTTP 端口"],
  httpsPort: ["HTTPS port", "HTTPS 端口"],
  useSSL: ["Enable HTTPS", "启用 HTTPS"],
  cert: ["Certificate file", "证书文件"],
  key: ["Private key file", "私钥文件"],
  runtime: ["PHP-FPM version", "PHP-FPM 版本"],
  static: ["Static site", "静态站点"],
  apply: ["Apply to Nginx", "应用到 Nginx"],
  staged: ["Saved. Start Nginx to validate and serve the sites.", "站点已保存。启动 Nginx 后验证并访问。"],
  ports: ["Enter port numbers from 1 to 65535.", "请输入 1 到 65535 的端口。"],
})
export const siteText = (key: string) => t("sites." + key)
