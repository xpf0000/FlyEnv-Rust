# NodeJS 行为核对

[验收场景](checks.md) · [环境与复现步骤](../README.md) · [模块说明](../../../../modules/language-runtime.md)

每项第一行核对原版入口，第二行核对反例或 Native 引入的效果。修订为工作区起点。实际运行内容包含本次变更，文件依据见本轮差异清单。

## node.project-registration

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/Project.ts)

PARITY module.node node.project-registration node.project-registration.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d language-editor 新增服务排在原有两行前，ID 非空且不同，已准备好 .flyenv。node-projects 校验修改、搜索、删除和再次读取。

PARITY module.node node.project-registration node.project-registration.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 的两个应用上下文不能替换相同修订。损坏文档保留原字节，删除不删除项目目录或其内容，未知字段由保存路径保留。

## node.project-foreground

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/LanguageProject/index.ts)

PARITY module.node node.project-foreground node.project-foreground.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 在真实窗口启动 Node 24.14.0 和 22.14.0，HTTP 返回各自版本，先后核实独立 PID 和侧栏重启后的新 PID，退出回收两组。

PARITY module.node node.project-foreground node.project-foreground.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 替换无效的运行文件后，另一个服务和原有 PID 未受影响。控制器测试检查重复请求仅派发一次，停止失败不进入重启，销毁后迟到结果无提示。

## node.project-documents

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/LogViewer.vue)

PARITY module.node node.project-documents node.project-documents.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d Node 日志抽屉没有标题栏，先显示无日志，再切至错误日志和 Audit。清空、截断和新一代多字节文件均能读到新尾行。

PARITY module.node node.project-documents node.project-documents.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 空日志不允许清空。换代后不含截断前一代的 added after truncation，关闭切另一 ID 的 Audit 读到 project 1，无串写。

## node.project-config-files

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ConfigViewer.vue)

PARITY module.node node.project-config-files node.project-config-files.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗从 First 切换 Second，取消放弃后仍有 active=1，保存只改变当前项目第二份配置。没有多余标题、搜索或重载入口，恢复默认禁用。

PARITY module.node node.project-config-files node.project-config-files.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 外部替换后保留草稿并显示冲突，确认切走后重新读到 external update。需授权的外部项没有可写编辑器，另存和覆盖单独复测。

## node.project-environment-drawer

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/config.vue)

PARITY module.node node.project-environment-drawer node.project-environment-drawer.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 实窗点项目环境读取其 .flyenv，node-project-documents 检查独立修订与草稿。project_actions 同时核对各语言已存在的环境文件。

PARITY module.node node.project-environment-drawer node.project-environment-drawer.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 伪造位置、换成符号链接和过期修订均被拒绝。普通配置、环境与日志不共用目标状态，不请求默认模板。

## node.project-interactive-sudo

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectItem.ts)

PARITY module.node node.project-interactive-sudo node.project-interactive-sudo.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 交互行、侧栏和启动组分别验证终端意图。sudo_edit 校验运行服务的交互预检，完成提交后按新修订申请一次显式重启。

PARITY module.node node.project-interactive-sudo node.project-interactive-sudo.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 无 PID 的派发不标记运行，后台启动组、旧修订或重复请求不能复用意图。终端由测试适配器接收，未实际输入管理员口令。

## node.project-pid-file

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/fork/module/LanguageProject/index.ts)

PARITY module.node node.project-pid-file node.project-pid-file.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 shell 创建 PID 文件，终端门禁跟踪实际子进程。改写文件为测试主进程 PID 后，停止仍只作用于已确认的原目标。

PARITY module.node node.project-pid-file node.project-pid-file.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 将非子进程填为启动 PID 被拒绝。旧登记和不支持的终端配置既不派发，也不清空已有 PID 文件。

## node.project-startup-identity

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/StartupGroup/class/StartupGroupRuntime.ts)

PARITY module.node node.project-startup-identity node.project-startup-identity.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 启动组测试以保存的路径和项目 ID 解析目标，只有交互组可请求项目终端。混合成员可独立完成，显式重试只处理未完成项。

PARITY module.node node.project-startup-identity node.project-startup-identity.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 丢失身份、无服务能力、路径变化或旧快照不获取运行权限。冷启动与手动启动分开，拒绝不阻塞无关项目。

## node.project-cold-runtime

[独立前审](../../../../reviews/language-runtime/shared-2-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/core/Module/Module.ts)

PARITY module.node node.project-cold-runtime node.project-cold-runtime.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d cold_group_start_and_service_refresh_keep_both_bindings 在冷启动读取两个绑定时并发刷新，两个运行目标均仍可用。

PARITY module.node node.project-cold-runtime node.project-cold-runtime.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 同一模块在排队期间被取代的扫描不执行，跟随请求共享有效结果。失败读取仍能从刷新入口恢复，不把一次失败当成空安装成功。

## node.project-legacy-defaults

[独立前审](../../../../reviews/language-runtime/shared-3-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectItem.ts)

PARITY module.node node.project-legacy-defaults node.project-legacy-defaults.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d partial_runtime_records 对同路径两项原版记录补不同 ID，默认非服务、3000、无环境。二次读取相同，重排后 ID 仍指向同项，保留扩展字段。

PARITY module.node node.project-legacy-defaults node.project-legacy-defaults.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 纯读取不回写。无来源标记的损坏端口及显式 null 仍为无效，旧终端意图清零。重复 ID、未知命令模式及不完整保存请求被拒。

## language.config-import-baseline

[独立前审](../../../../reviews/language-runtime/shared-files-4-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/Conf/setup.ts)

PARITY module.node language.config-import-baseline language.config-import-baseline.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d 真实 Open 面板导入 Runtime-Input.ini 后直接保存，原目标内容不变。继续编辑后才更新目标。多字节文件按字节数验证 5 MiB 边界。

PARITY module.node language.config-import-baseline language.config-import-baseline.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 超过界限一个字节拒绝导入且不修改输入。编辑期间外部写入仍触发磁盘修订冲突，不把导入内容当成磁盘原件。

## language.open-panel-visibility

[独立前审](../../../../reviews/language-runtime/shared-files-4-pre.md) · [原版代码](https://github.com/xpf0000/FlyEnv/blob/c39c72dfa6bbfcd61c65fae29231b99460e8bc7c/src/render/components/LanguageProjects/ProjectEdit.vue)

PARITY module.node language.open-panel-visibility language.open-panel-visibility.mac.forward a8715b64e8bbe9b2e6c9ee9defabbe160453200d AppKit 最右列可见单独命名的隐藏 .runtime-visible.ini，选择正常 Runtime-Input.ini 回填编辑器。目录动作通过独立单选路径校验。

PARITY module.node language.open-panel-visibility language.open-panel-visibility.mac.reverse a8715b64e8bbe9b2e6c9ee9defabbe160453200d 没有把输入文件名误判为隐藏项。两次取消都保持草稿，文件和目录入口分离。未启用运行时选项的宿主调用保留原面板默认值。
