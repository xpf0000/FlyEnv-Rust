import { registerMessages } from "../../lang"

registerMessages("mailpitFields", {
  "MP_DATABASE": [
    "Private SQLite path such as data/inbox.sqlite. Leave disabled for a temporary inbox.",
    "使用私有 SQLite 路径，例如 data/inbox.sqlite。停用后使用临时邮箱。"
  ],
  "MP_LABEL": [
    "Set an optional label to identify this Mailpit instance. This adds the label to the web UI, SMTP and POP3 servers.",
    "设置可选标签来标识此 Mailpit 实例。这会将标签添加到 Web UI、SMTP 和 POP3 服务器。"
  ],
  "MP_TENANT_ID": [
    "Set a tenant ID (table prefix). This is used to isolate the data from other Mailpit instances sharing the same data file (see docs).",
    "设置租户ID（表前缀）。这用于将数据与共享同一数据文件的其他 Mailpit 实例隔离（请参阅文档）。"
  ],
  "MP_MAX_MESSAGES": [
    "Maximum number of messages to store. Mailpit will periodically delete the oldest messages if greater than this. Set to 0 to disable auto-deletion (see docs).",
    "要存储的最大消息数。如果大于此值，Mailpit 将定期删除最旧的邮件。设置为 0 以禁用自动删除（请参阅文档）。"
  ],
  "MP_MAX_AGE": [
    "Maximum age of messages to store in either (h)ours or (d)ays. Mailpit will periodically delete the oldest messages if greater than this. The value must be either in hours (Example: --max-age 36h) or days (Example: --max-age 14d) (see docs).",
    "消息存储的最长期限（小时）或（天）。如果大于此值，Mailpit 将定期删除最旧的邮件。该值必须以小时为单位（例如：--max-age 36h）或天（例如：--max-age 14d）（请参阅文档）。"
  ],
  "MP_USE_MESSAGE_DATES": [
    "Use message header date as the Mailpit received date & time instead of the SMTP-received date & time.",
    "使用邮件标头日期作为 Mailpit 接收日期和时间，而不是 SMTP 接收日期和时间。"
  ],
  "MP_IGNORE_DUPLICATE_IDS": [
    "Ignore duplicate messages based on Message-Ids.",
    "根据消息 ID 忽略重复消息。"
  ],
  "MP_LOG_FILE": [
    "Use a private log such as logs/mailpit.log.",
    "使用私有日志路径，例如 logs/mailpit.log。"
  ],
  "MP_QUIET": [
    "Quiet logging (errors only)",
    "安静记录（仅错误）"
  ],
  "MP_VERBOSE": [
    "Verbose logging (debug)",
    "详细日志记录（调试）"
  ],
  "MP_UI_BIND_ADDR": [
    "Use 127.0.0.1 and a separate port from 1024 to 65535.",
    "使用 127.0.0.1 和独立的 1024 至 65535 端口。"
  ],
  "MP_WEBROOT": [
    "Set the webroot for web UI & API, for example mail would result in http://0.0.0.0:8025/mail/.",
    "设置 Web UI 和 API 的 Webroot，例如邮件将生成 http://0.0.0.0:8025/mail/。"
  ],
  "MP_UI_AUTH_FILE": [
    "Specify a password file for web UI & API basic authentication (see docs). Choose a private file in mailpit/inputs.",
    "指定 Web UI 和 API 基本身份验证的密码文件（请参阅文档）。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_UI_TLS_CERT": [
    "TLS certificate for web UI & API (ie: HTTPS). This option requires the --ui-tls-key argument or MP_UI_TLS_KEY environment variable to be set. Choose a private file in mailpit/inputs.",
    "Web UI 和 API 的 TLS 证书（即：HTTPS）。此选项需要设置 --ui-tls-key 参数或 MP_UI_TLS_KEY 环境变量。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_UI_TLS_KEY": [
    "TLS key for web UI & API (ie: HTTPS). This option requires the --ui-tls-cert argument or MP_UI_TLS_CERT environment variable to be set. Choose a private file in mailpit/inputs.",
    "Web UI 和 API 的 TLS 密钥（即：HTTPS）。此选项需要设置 --ui-tls-cert 参数或 MP_UI_TLS_CERT 环境变量。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_API_CORS": [
    "Set API CORS Access-Control-Allow-Origin header if you require cross-domain browser requests.",
    "如果需要跨域浏览器请求，请设置 API CORS Access-Control-Allow-Origin 标头。"
  ],
  "MP_BLOCK_REMOTE_CSS_AND_FONTS": [
    "Local capture always enables this option. Block all browser access to remote CSS and fonts imported via message stylesheets. Mailpit uses the HTTP Content Security Policy (CSP) method to block these. This does not block remote images or clicking on external link.",
    "本地收件模式始终启用此选项。阻止所有浏览器访问通过消息样式表导入的远程 CSS 和字体。 Mailpit 使用 HTTP 内容安全策略 (CSP) 方法来阻止这些内容。这不会阻止远程图像或单击外部链接。"
  ],
  "MP_ENABLE_SPAMASSASSIN": [
    "Unavailable in local capture mode. Leave disabled.",
    "本地收件模式不支持此选项，请保持停用。"
  ],
  "MP_ALLOW_UNTRUSTED_TLS": [
    "Unavailable in local capture mode. Leave disabled.",
    "本地收件模式不支持此选项，请保持停用。"
  ],
  "MP_SMTP_BIND_ADDR": [
    "Use 127.0.0.1 and a separate port from 1024 to 65535.",
    "使用 127.0.0.1 和独立的 1024 至 65535 端口。"
  ],
  "MP_SMTP_AUTH_FILE": [
    "Specify a password file for SMTP authentication (see docs). Choose a private file in mailpit/inputs.",
    "指定 SMTP 身份验证的密码文件（请参阅文档）。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_SMTP_AUTH_ACCEPT_ANY": [
    "Accept any SMTP username and password, including none. Use this to basically allow anything.",
    "接受任何 SMTP 用户名和密码，包括无。使用它基本上可以允许任何事情。"
  ],
  "MP_SMTP_TLS_CERT": [
    "TLS certificate for SMTP STARTTLS. This option requires the --smtp-tls-key argument or MP_SMTP_TLS_KEY environment variable to be set. Choose a private file in mailpit/inputs.",
    "SMTP STARTTLS 的 TLS 证书。此选项需要设置 --smtp-tls-key 参数或 MP_SMTP_TLS_KEY 环境变量。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_SMTP_TLS_KEY": [
    "TLS key for SMTP STARTTLS. This option requires the --smtp-tls-cert argument or MP_SMTP_TLS_CERT environment variable to be set. Choose a private file in mailpit/inputs.",
    "SMTP STARTTLS 的 TLS 密钥。此选项需要设置 --smtp-tls-cert 参数或 MP_SMTP_TLS_CERT 环境变量。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_SMTP_REQUIRE_STARTTLS": [
    "Require all SMTP clients to use STARTTLS encryption. If set to true, the only allowed commands are NOOP, EHLO, STARTTLS and QUIT (as specified in RFC 4954) until the connection is upgraded to STARTTLS.",
    "要求所有 SMTP 客户端使用 STARTTLS 加密。如果设置为 true，则在连接升级到 STARTTLS 之前，唯一允许的命令是 NOOP、EHLO、STARTTLS 和 QUIT（如 RFC 4954 中指定）。"
  ],
  "MP_SMTP_REQUIRE_TLS": [
    "Require all SMTP clients to use SSL/TLS encryption. If set to true, all connections to the SMTP server must be handled over TLS. This is different to STARTTLS which requires the initial connection to be unencrypted. Note that this option disables STARTTLS and may reduce client compatibility.",
    "要求所有 SMTP 客户端使用 SSL/TLS 加密。如果设置为 true，则所有与 SMTP 服务器的连接都必须通过 TLS 进行处理。这与 STARTTLS 不同，STARTTLS 要求初始连接未加密。请注意，此选项会禁用 STARTTLS，并可能会降低客户端兼容性。"
  ],
  "MP_SMTP_AUTH_ALLOW_INSECURE": [
    "Typically either STARTTLS or TLS is enforced for all SMTP authentication. This option allows insecure PLAIN & LOGIN SMTP authentication when using STARTTLS.",
    "通常，对于所有 SMTP 身份验证都强制执行 STARTTLS 或 TLS。使用 STARTTLS 时，此选项允许不安全的 PLAIN 和 LOGIN SMTP 身份验证。"
  ],
  "MP_SMTP_STRICT_RFC_HEADERS": [
    "Force Mailpit to return an SMTP error if message headers contain \\n instead to \\r\\n line breaks. By default Mailpit will silently fix incorrect line breaks generated by some broken sendmail clients (see related GitHub issue).",
    "如果邮件标头包含 \\n 而不是 \\r\\n 换行符，则强制 Mailpit 返回 SMTP 错误。默认情况下，Mailpit 会默默地修复由某些损坏的 sendmail 客户端生成的错误换行符（请参阅相关的 GitHub 问题）。"
  ],
  "MP_SMTP_MAX_RECIPIENTS": [
    "Maximum number of SMTP recipients allowed per message.",
    "每封邮件允许的 SMTP 收件人最大数量。"
  ],
  "MP_SMTP_ALLOWED_RECIPIENTS": [
    "Only allow SMTP recipients matching a regular expression. Use this to restrict incoming mail to only those sent to a pre-defined list. An example would be --smtp-allowed-recipients '{'@'}example.com$' to only allow emails sent to recipients ending in {'@'}example.com.",
    "仅允许与正则表达式匹配的 SMTP 收件人。使用此选项可将传入邮件限制为仅发送到预定义列表的邮件。例如 --smtp-allowed-recipients '{'@'}example.com$' 仅允许将电子邮件发送给以 {'@'}example.com 结尾的收件人。"
  ],
  "MP_SMTP_DISABLE_RDNS": [
    "Local capture always enables this option. Disable SMTP reverse DNS lookups. SMTP will by default try resolve the hostname of the IP address of the connecting client, however in test networks this can sometimes be problematic causing delays for every message delivered.",
    "本地收件模式始终启用此选项。禁用 SMTP 反向 DNS 查找。默认情况下，SMTP 将尝试解析连接客户端的 IP 地址的主机名，但在测试网络中，这有时可能会出现问题，导致每条消息传送延迟。"
  ],
  "MP_SMTP_RELAY_CONFIG": [
    "Unavailable in local capture mode. Leave disabled.",
    "本地收件模式不支持此选项，请保持停用。"
  ],
  "MP_SMTP_RELAY_ALL": [
    "Unavailable in local capture mode. Leave disabled.",
    "本地收件模式不支持此选项，请保持停用。"
  ],
  "MP_SMTP_RELAY_MATCHING": [
    "Unavailable in local capture mode. Leave disabled.",
    "本地收件模式不支持此选项，请保持停用。"
  ],
  "MP_POP3_BIND_ADDR": [
    "Use 127.0.0.1 and a separate port from 1024 to 65535.",
    "使用 127.0.0.1 和独立的 1024 至 65535 端口。"
  ],
  "MP_POP3_AUTH_FILE": [
    "Specify a password file for POP3 authentication (see docs). Choose a private file in mailpit/inputs.",
    "指定 POP3 身份验证的密码文件（请参阅文档）。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_POP3_TLS_CERT": [
    "TLS certificate for POP3 SSL/TLS. This option requires the --pop3-tls-key argument or MP_POP3_TLS_KEY environment variable to be set. Choose a private file in mailpit/inputs.",
    "POP3 SSL/TLS 的 TLS 证书。此选项需要设置 --pop3-tls-key 参数或 MP_POP3_TLS_KEY 环境变量。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_POP3_TLS_KEY": [
    "TLS key for POP3 SSL/TLS. This option requires the --pop3-tls-cert argument or MP_POP3_TLS_CERT environment variable to be set. Choose a private file in mailpit/inputs.",
    "POP3 SSL/TLS 的 TLS 密钥。此选项需要设置 --pop3-tls-cert 参数或 MP_POP3_TLS_CERT 环境变量。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_TAG": [
    "Auto-tag matching messages, e.g. fixture=subject:fixture.",
    "为匹配的邮件添加标签，例如 fixture=subject:fixture。"
  ],
  "MP_TAGS_CONFIG": [
    "Load tags filters from yaml configuration file (see docs). Choose a private file in mailpit/inputs.",
    "从 yaml 配置文件加载标签过滤器（请参阅文档）。请选择 mailpit/inputs 内的私有文件。"
  ],
  "MP_TAGS_TITLE_CASE": [
    "Enforces TitleCasing for all newly-created tags (see docs).",
    "对所有新创建的标签强制使用 TitleCasing（请参阅文档）。"
  ],
  "MP_TAGS_DISABLE": [
    "Disable specific auto-tagging. This option takes a comma-separated list of options (see docs).",
    "禁用特定的自动标记。此选项采用逗号分隔的选项列表（请参阅文档）。"
  ],
  "MP_WEBHOOK_URL": [
    "Unavailable in local capture mode. Leave disabled.",
    "本地收件模式不支持此选项，请保持停用。"
  ],
  "MP_WEBHOOK_LIMIT": [
    "Rate limited webhook requests per second. To prevent potentially overloading the webhook server, this is rate limited by default to a maximum of 1 request per second (see docs).",
    "每秒的 Webhook 请求速率受到限制。为了防止 Webhook 服务器可能过载，默认情况下将速率限制为每秒最多 1 个请求（请参阅文档）。"
  ]
})
