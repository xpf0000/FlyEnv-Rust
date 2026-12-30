# Typesense 正反向核对

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。新版起点 a8715b64e8bbe9b2e6c9ee9defabbe160453200d，受测内容包括启动时已有变更和本次工作区修改。

[运行步骤、边界和原始结果](checks.md) · [逐项范围](../../../../reviews/search-engines-pre.md)

## typesense.installed-service

原版 允许版本命令非零输出，INI 先 server 再根级，按需建数据目录后带配置及日志目录启动。

保护边界 保留版本命令特例及 INI 优先级。日志目录先于数据目录准备，日志失败不创建数据目录。启动读取受保护配置快照，两秒后核实 API、peering 和版本。保留目录身份、认证、匿名输出文件句柄和回环限制。

PARITY module.typesense typesense.installed-service typesense.installed-service.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 29.1 与 30.2 真实非零退出版本命令仍可识别。INI 先取 server 再取根，创建所需目录后通过 --config 和 --log-dir 启动，认证写入及重开搜索成功。停止使用 INT，超时后仍可对原 PID 重试。

PARITY module.typesense typesense.installed-service typesense.installed-service.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 错误和空密钥均被拒绝，两个监听指向同一 PID。异版数据标记阻止接管，失败只撤回本次创建且仍为空的目录标记，旧标记和原索引保留。重试后收回进程，保留所选安装。

## TS-UI

原版 四页，缺主配置才初始化双文件，无常用或地球，日志为共享 typesense.log。

保护边界 页面和初始化触发同原版。新文件保留既有随机 API 密钥、回环地址及默认关闭 CORS，原版 xyz 和任意来源访问不会写入新配置。探测失败时保留旧备注和安装身份检查。未验证路径不写环境或别名，不允许停掉正常实例去启动失效项。保留既有 A7.3 对运行进程的监管与按需扫描。原版显现会取安装列表，隐藏时尝试停止。新版显示偏好只改变入口，未以此停服或再次扫描。

PARITY module.typesense TS-UI TS-UI.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 四页只有一份 INI 和共享 typesense.log。新数据根访问状态不写配置，首次读取才写主文件和默认副本。有主文件再读不补缺失的默认副本。无版本行的提示、四项备注键、刷新、菜单和顺序实测通过。启动组可按路径保存和重开该行。每次写完等 800 毫秒，到期时合并停止或等待新代启动成功后再次停止。更晚提交的保存按编辑器跟进。在设置页开服务、隐藏单项、恢复和隐藏整类后核对 showItem、PID 和退出清理。配置与日志的着色依据原版编辑器参数。

PARITY module.typesense TS-UI TS-UI.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 服务页无地球，配置无常用或文档，启用访问日志后也未添加访问或启动日志页。现存服务的凭据经编辑与清空回执仍保持遮蔽。已保存的路径匹配失败版本时，默认阻断后续成员，勾选继续后依次执行。未覆盖有效选择，环境请求均拒绝。普通服务失败不自动重试，显式操作或换代不重放旧请求。隐藏保持原进程和监测，恢复时沿用同一 PID。仅 opensearch.yml 走 YAML，高亮使用可见文本标记。其他配置和全部日志使用 INI，文件内容未因显示而改写。

## TS-REL

原版 提平 tar.gz，首次 tap 与公式查询并行，含 @ 版本，按结果重读并记忆尝试。

保护边界 首次独立发起 tap 和公式查询，单侧失败不丢失另一侧结果。保留系统变更确认，明确同意后执行 brew tap typesense/homebrew-tap，重读目录并保留尝试记录。安装使用规范命名空间 typesense/tap。

PARITY module.typesense TS-REL TS-REL.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 9 个原目录版本通过校验，官方 30.2 的 tar.gz 解包并找到真实 typesense-server。缺 tap 仍查询基础名和带 @ 的版本，确认添加后重读有效配方。

PARITY module.typesense TS-REL TS-REL.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 拒绝首次 tap 后未写系统，切源不再重复询问。外部同名配方不进命令，待信任、元数据失败与可安装项分别呈现。修复信任不执行安装。
