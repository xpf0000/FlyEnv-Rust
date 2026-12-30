# OpenSearch 常用配置独立前审

基线为 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，`yarn.lock` 和本地 Element Plus 同为 2.14.4。核对 `tests/parity/original-renderer/search-opensearch.py 的输出目录` 和 `docs/v1/evidence/macos/original/opensearch-plugin/shots` 的 `layout.jsonl`、`receipts.jsonl` 与原图。未打开应用或读取迁移实现。下列数值为 macOS 逻辑像素，颜色按深色、浅色顺序给出。

## 布局与静止状态

- `plugins/opensearch/render/Index.vue:2–8,51` → `Config.vue:2–64` → `src/render/components/Conf/index.vue:2–62`。选定版本后只有 opensearch.yml 有常用页，源码编辑器隐藏保留，公共底栏仍在，关闭恢复默认。切文件按文件名重建 Conf，模式取 `ConfStore.types.opensearch`，另外两文件强制源码。
- `src/render/style/index.scss:3–10,226–231,244–249,315–366`。内卡 body 左上 (69 或 304,149.5)，依次叠加 body 8、滚动容器 p-4 16、两个兄弟块各 p-2 8。正文 x 为 101 或 336，右距窗口 64。系统字体，主标题 14/24.5 常规字重，#e5eaf3 / #193252。说明和停止提示 12/16，同色 opacity .6，折行随内容。开发块水平 gap 12，文字列标题与说明无间隔，开关对整列居中。两个块之间 16，TLS 块内纵向 gap 12。
- `captures.cjs:14,21,74,126,167,199,218–223` 先将指针移到 (0,0)，之后脚本调用 click。常用页图无悬浮、无输入焦点，选择按钮无蓝底。空证书图由脚本调用 focus 并清空，仅用来核对占位与禁用。原图经 2× 捕获后缩至逻辑宽，细边颜色以 CSS 为准。

|窗口 / 语言|正文 x / 宽|开关 y / 开发说明行数|TLS 标题 / 说明 y|证书 / 私钥 y|生成 / 提示 y|
|---|---|---|---|---|---|
|800×600 中深|101 / 635|193.75 / 2|254 / 290.5|334.5 / 378.5|422.5 / 466.5|
|900×800 中深|101 / 735|193.75 / 2|254 / 290.5|334.5 / 378.5|422.5 / 466.5|
|1200×800 英浅|336 / 800|193.75 / 2|254 / 290.5|334.5 / 378.5|422.5 / 466.5|
|1480×800 中浅|336 / 1080|185.75 / 1|238 / 274.5|318.5 / 362.5|406.5 / 450.5|

开发标题 y181.5，说明 y206，两者 x 都是正文 x+52。TLS 说明四组均两行。标题位置从行高和相邻实测框推算。800×600 的滚动视口 y173.5…477，提示末行被裁。成功后原图 `tls-success` 保持当前位置，`tls-result` 是脚本滚动 129.5 后打开目录按钮 y445…477，底栏固定，无自动滚底。

## 控件

依据 `theme-chalk/{el-switch,el-input,el-button,el-scrollbar,el-card,base}.css`、`dark/css-vars.css` 和 FlyEnv 的 `style/dark.scss:85–87`、`style/theme/light-tokens.scss`。深色卡内 `--el-fill-color-blank` 指向卡底。原图已取样确认开关、路径中段、两端及普通按钮底色。

- 开关外框 40×32，轨道 40×20、R10、边 1。白点 16×16，距外边 2。关为 #4c4d4f / #d9e5f2，开为主题蓝 #409eff / #1573e6。侧栏的成功绿色不适用。禁用整体 opacity .6，等待应用仍显示旧值。
- 输入组通宽、高 32，外圆角 4，内接缝直角。中段四边 1px 内描边 #4c4d4f / #d9e5f2，端块只描上、下、最外侧，两条分缝各 1px。中段 padding 1px 11px，单行 14/30，字 #cfd3dc / #193252，底 #282b3d / #fff，占位 #8d9095 / #91a4bf。悬浮、聚焦只改中段描边，分别为 #6c6e72 / #c0c4cc、主题蓝，失焦恢复。
- 两端底 #262727 / #f8fbff，字均 #909399。前缀 14/32、左右 20，空值时占位与前缀同文。中证书、私钥宽都为 91.234，英分别为 127.930、133.031。右端单个 `…` U+2026，43.8125×32，14/14、500。外层左右 20 被按钮 margin 0 -20 抵消，按钮透明、继承字色，悬浮仍透明。
- TLS 生成与打开目录均靠左普通描边按钮，字和底与输入中段相同，边同开关关闭色，R4，14/14、500，padding 8px 15px，高 32。生成宽中 132.797、英 217.039，目录宽中 117.688、英 201.992。禁用字为白 50% / #91a4bf，边 #414243 / #e8f0f8。生成中保留按钮文案，左侧 14px 旋转图标加 6px 间隙，宽增 20，遮罩黑 / 白约 30%。

## 行为约束

- `Config.vue:87–115,144–195`、`store.ts:40–85`。开发状态按规范化安装路径读取和持久化。未选路径、当前路径切换中、TLS 生成中锁开关。服务运行时可切换，成功提示重启，关闭另有安全提示。仅运行或忙时再询问重启，取消保留修改，确认才重启。原件取消有未处理的 cancel，记录于收据。
- 默认值各取 `BaseDir/CA/FlyEnv-Root-CA.crt` 和同名 `.key`，均可键入，不掩码。每个 `…` 仅打开一次 `openFile`，无扩展名筛选，选中首个文件只改本行，取消不清空。输入及选择器没有跟随生成按钮禁用。未选路径、run、running、当前路径应用开发模式中、任一值为空禁生成，停止提示始终可见。
- `LocalTLS.ts:28–54,65–102`。生成使用快照、共享进行中的请求、清旧结果，忽略 200 进度，0 成功，120 秒超时不重放。只在相同路径展示结果，提示后 12px 接结果，12/16 全色 break-all，初始化说明、备份、打开目录之间 gap 8。备份标签接 ASCII `: ` 与路径，按钮调用 `shell.openPath(result.directory)`。调用 Conf.update 后文件一直存在时旧源码仍在，换文件重建才刷新，见 beforeRemount 与 afterRemount。原版收据使用内存对话框与后端夹具。

## 双语原文

由 `plugins/opensearch/lang/{zh,en}.ts` 直接提取。`lang/index.ts` 先匹配小写完整语言，再取连字符前语言，最后回退英文。长说明按实际宽度折行。

|键|中文|英文|
|---|---|---|
|devMode|本地开发模式|Local Development Mode|
|devModeDesc|为本地开发关闭 OpenSearch 安全插件：9200 端口走纯 HTTP、无认证。压缩包自带的 demo TLS 配置会被注释保留以便回滚。请勿将开发模式的节点暴露到不可信网络。|Disables the OpenSearch security plugin for local development: plain HTTP on port 9200, no authentication. The bundled demo TLS settings are commented out (kept for rollback). Never expose a dev-mode node to an untrusted network.|
|tlsTitle|本地 TLS 证书|Local TLS certificates|
|tlsDescription|复用 FlyEnv 根 CA、SSL 证书工具生成的 CA，或 mkcert 的 rootCA.pem 和 rootCA-key.pem。为 localhost、本机名称、127.0.0.1 和 ::1 生成独立的节点及管理证书，并启用 HTTPS；CA 私钥保留在原位置。|Reuse the FlyEnv root CA, a CA from the SSL certificate tool, or mkcert rootCA.pem and rootCA-key.pem. Generates separate node/admin certificates for localhost, this computer name, 127.0.0.1 and ::1; enables HTTPS. The CA private key stays in its original location.|
|tlsCACert|CA 证书|CA certificate|
|tlsCAKey|CA 私钥|CA private key|
|tlsConfigure|生成并配置 TLS|Generate and configure TLS|
|tlsStopFirst|请先选择已停止的 OpenSearch 版本及配对的 CA 证书和私钥。|Select a stopped OpenSearch version and its CA certificate/private key first.|
|tlsInitialization|已有用户和角色保持不变。新建安全索引需另外使用安装包中的 securityadmin 工具，配合本目录的 admin.pem、admin-key.pem 和 root-ca.pem 初始化；配置 TLS 不会创建登录密码。|Existing users and roles are preserved. For a new security index, initialize it separately using the bundled securityadmin tool with admin.pem, admin-key.pem and root-ca.pem from this directory. TLS configuration does not create a login password.|
|tlsBackup|配置备份|Configuration backup|
|tlsOpenDirectory|打开证书目录|Open certificate directory|
|tlsConfigured|本地 TLS 已配置，启动 OpenSearch 后生效。|Local TLS configured. Start OpenSearch to apply it.|
|devModeRestartTip|重启 OpenSearch 服务后生效。|Restart the OpenSearch service for the change to take effect.|
|devModeRestartNow|立即重启|Restart now|
|devModeDisableAdminTip|安全插件已重新启用。请配置 TLS；新建集群还需初始化安全索引和管理员凭据。|Security plugin re-enabled. Configure TLS; a new cluster also needs its security index and administrator credentials initialized.|
