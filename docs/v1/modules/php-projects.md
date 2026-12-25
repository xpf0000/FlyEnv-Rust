# macOS PHP 项目

PHT7 的独立验收。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。先核对 [原版十张实拍](../evidence/macos/original/php-projects/measurements.md)、PHP/{Index,Module,aside}、LanguageProjects/{index,ProjectEdit,ASide,Project,ProjectItem,setup,ports}、fork/module/LanguageProject/index.ts、fork/util/{ServiceStart,MacTerminal}.ts 和 StartupGroup。历史 42dce943、f84aed13、96a8f0bf、bae40f9f、89f834c4。另见 [PHP 入口](php-entry.md)。第五个新建项目标签另属 PHT8。

| ID | 用户行为与验证 |
|---|---|
| PHPJ1 | 默认 PHP Projects / PHP项目，接续 Service、Version、Composer。PHP-FPM 保持独立。表头搜索路径、备注、版本，项目列表可横滚到操作和排序。非忙行双击快编，Esc 放弃，改备注不重启，改主端口或 CLI 按已登记服务身份停止再启动，失败保留可重试状态。切页卸载清事件。列表及抽屉两处选择系统环境或有效已启用的 phpBin，缺字段回退 path/bin/php。保留原始版本与路径的失效绑定提示。 |
| PHPJ2 | 共用项目编辑器，新增默认服务、端口 3000、空命令，无 PHP 特有预设。非服务仅基本信息和版本。命令或文件、环境文本或文件、PID、配置、日志和 sudo 按共享规则。未激活已有三条禁止再新增，授权看实时状态。主端口和附加端口十进制 1–65535 去重，保留损坏存量告警，阻断错误链接。核对 language-project-ports-test。 |
| PHPJ3 | 项目列表合并并发读取，持久化不保存运行态。按项目 ID 修改 .flyenv，保留其他配置。绑定 CLI 变化同步目录环境，先验证目录授权和 shell 初始化，失败不新增或遗留新授权。完整编辑或删除前确认旧进程停止，失败保留记录和授权，删除不删项目文件。核对旧版 flyenv-php-projects、flyenv-projects-dirs 语义，保留 V1 私有存储和测试 HOME，拒绝写入真实资料。 |
| PHPJ4 | 绑定 CLI 和原程序版本、路径、文件身份。指定 CLI 提供 php 命令，系统模式走环境，cwd 为项目目录。命令、文件、环境、输出和错误日志、项目环境 .flyenv、复制路径、非空配置列表、在终端运行服务、进入目录终端、访达、VSCode、PhpStorm、WebStorm、Sublime、排序删除共用 LanguageProjects。后台拒绝 sudo，终端交互须有授权，清理过期 PID，只认本次启动的进程，交互终端无 PID 文件不标运行，普通模式无 PID 文件仍校验本次启动返回的 PID。私有项目日志和配置键不得串至 PHP ini 或 FPM 日志。测真实 PHP HTTP、工作目录和版本，失败、文件变化及退出清理。 |
| PHPJ5 | PHP 侧栏仅项目，禁用时用 php.projectSwitchDisabledTip。侧栏和托盘共用 PHP 服务项目聚合开关，批量启动按主端口去重、跳过已运行项，停止可并行，报告首个失败。启动组按模块、ID、路径、服务标志及目录存在性解析单项目，串行正序启动、逆序停止，遵守 continueOnFailure。PHP-FPM 继续只管理池。切页、隐藏和退出监管不丢，项目进程不得因 FPM 控件被误停，反向同理。Homebrew 和静态移除拒绝覆盖使用中的运行时。核对 macos-custom-terminal-test 和 site-data-directory-test 历史回归。 |

复用现有 LanguageProjects、ProjectRuns、文件版本和进程监管。项目 ID 与预期目录是操作身份，实际进程跟踪由 Rust 持有。通过模块契约接入。任何共享改动复测原有消费者。实机不可测项单列。

## PHPJ4 普通服务 PID 文件

PHP 的 ProjectRuntime 启用项目内 PID 文件。项目操作锁负责启动、编辑和停止，等待期间按父目录身份和文件名互斥。启动脚本可先退出。就绪需要本次私有进程组内的有效 PID，停止按登记组执行。复用原有命令、文件、日志和别名资源。应用退出由监管管道 EOF 触发回收。

[真实实例与 AppKit](../evidence/macos/php-goal-final/README.md#phpj4-普通服务-pid-文件) · [独立审查与差异](../reviews/module.php-delta-review.md#phpj4-普通服务后审)

## PHPJ4 Terminal PID 文件

显式 Terminal 启动有 PID 文件的 PHP 服务时，私有套接字先确认派发进程身份。核对 PID 文件与创建时间、父子链后登记，状态轮询与停止共用登记记录。停止期间保留重试入口。无 PID 文件继续显示派发回执。

[Terminal 实窗及回归](../evidence/macos/php-goal-final/README.md#phpj4-terminal-pid) · [后审范围](../reviews/module.php-delta-review.md#phpj4-terminal-pid-后审)
