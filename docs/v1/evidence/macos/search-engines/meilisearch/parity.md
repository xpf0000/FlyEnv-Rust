# Meilisearch 正反向核对

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d，受测内容包括启动时已有变更和本次工作区修改。

[运行步骤、边界和原始结果](checks.md) · [逐项范围](../../../../reviews/search-engines-pre.md)

## meilisearch.installed-service

原版 按目标 bin 取用户目录或主次版本目录，传共享 TOML，保留各版索引与两路启动输出。

保护边界 按 bin 决定工作目录，保存选择时不预建数据库。共享配置初始化失败不创建工作目录。启动传共享配置的受保护快照。两秒后核进程，HTTP 核版本和认证，TLS 以回环监听、PID 和真实程序确认归属，不代用户登录。TLS 外开使用 HTTPS。保留密钥遮蔽、回环、证书和数据归属约束，运行进程沿用禁用遥测保护。

PARITY module.meilisearch meilisearch.installed-service meilisearch.installed-service.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实测 1.51.0 与 1.24.0 按目标可执行文件分别落在 1.51 和 1.24 工作目录，使用共享 TOML，切换及重开能读取各自标记。两个日志按版本分开。两版配置 TLS 以后都能读到 HTTPS 根地址，要求客户端证书时拒绝匿名请求，有效的独立客户端可读健康状态。停止使用 INT，超时后仍可对原 PID 重试。

PARITY module.meilisearch meilisearch.installed-service meilisearch.installed-service.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d MCP 显式指定旧版时使用 fork 默认目录，页面选中项和已存外部目录未变。无效密钥、被替换的目录和不兼容索引不转交候选进程。重试后收回进程，保留所选安装。

## ME-UI

原版 四页，运行地球与目录操作，六组 28 项及源码双向保存，日志仅选中版本 stderr。

保护边界 完整分组、源码和文件操作，保留秘密值遮蔽及外开地址的回环和进程校验。常用页编辑只改动目标键，保留含等号的文本、注释和同前缀其他键。Rust 沿用已有字段限制，含未知标量的文本能读入但不允许覆盖，嵌套表读取和过期草稿写入均被拒绝。探测失败时保留旧备注和安装身份检查。未验证路径不写环境或别名，不允许停掉正常实例去启动失效项。保留既有 A7.3 对运行进程的监管与按需扫描。原版显现会取安装列表，隐藏时尝试停止。新版显示偏好只改变入口，未以此停服或再次扫描。

PARITY module.meilisearch ME-UI ME-UI.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 四页及工作目录工具栏同态复拍。原版六组 28 项和中英文 56 条说明逐项比对。勾选字段后保存、另存和切换源码都能取得最后一次编辑，选版仅展示错误流。无版本时目录铅笔可以打开，取消和选中均不新增绑定。无日志页保留三个禁用工具。无版本行的提示、四项备注键、刷新、菜单和顺序实测通过。启动组可按路径保存和重开该行。每次写完等 800 毫秒，到期时合并停止或等待新代启动成功后再次停止。更晚提交的保存按编辑器跟进。在设置页开服务、隐藏单项、恢复和隐藏整类后核对 showItem、PID 和退出清理。配置与日志的着色依据原版编辑器参数。

PARITY module.meilisearch ME-UI ME-UI.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 原版和新版均能逐键输入 100、空格，停顿超过 500 ms 后再输入 MB，配置保留中间的空格。手工输入裁掉两端空白，不改变选框返回的路径。关闭再开保留输入，新会话不会被旧的 500 ms 编辑覆盖。立即保存导入稿不写盘。访问入口只出现在运行状态，读取配置后校验归属。已保存的路径匹配失败版本时，默认阻断后续成员，勾选继续后依次执行。未覆盖有效选择，环境请求均拒绝。普通服务失败不自动重试，显式操作或换代不重放旧请求。隐藏保持原进程和监测，恢复时沿用同一 PID。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

## ME-REL

原版 单文件下载后设执行位并验版本，brew 查询 meilisearch，切源保留任务。

保护边界 原单文件和 Homebrew 两源。保留私有可执行权限、受管发布及删除归属检查，不把程序设为所有人可写。

PARITY module.meilisearch ME-REL ME-REL.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 46 条正式目录记录验证并复用。官方 1.24.0 单文件安装后有执行权限，服务行及缓存匹配。隔离 Homebrew 只查询 meilisearch，实际终端跨页返回后可继续显示和刷新。

PARITY module.meilisearch ME-REL ME-REL.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 远端列表拉取暂停时仍能核对旧行，返回后再公布新版本。并发两行时拒绝同版重复下载。取消慢行不移除已完成行，换包重试后两版均安装。卸载取消零执行，确认后只变更目标。
