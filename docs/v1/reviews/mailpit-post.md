# Mailpit 独立后审

独立审查人 /root/post。对照固定原版、实际 diff、冻结窗口与[观察记录](../evidence/macos/mailpit-delta/README.md)。首次检查指出扫描回退、保护项默认值；后续发现浏览器仅见按钮、运行中卸载缺证。a336eee2 补实测。用户定界后按原版模板和 FlyEnv 交接复审，b0c80232 修复同端口重启与普通文件路径，49cc012d 补正式窗口恢复默认。五项批准仅限 macOS arm64 FlyEnv 集成。保留原版夹具空侧栏、原生行高与环境标记差异。以下是主审按独立结论整理的对应记录。

- mailpit.dual-listener-inbox 批准。旧进程与候选地址重叠已单测，同端口其他地址仍预占。
- mailpit.entry-rows 批准。版本探测共用离线回退，意外退出按运行代次提示。
- mailpit.config-log 批准。按用户要求传递手工项和原版默认值，外部路径与日志换档身份已补测。
- mailpit.releases 批准。损坏缓存重取，运行中删除按收据身份核验，取消保留 PID。
- mailpit.brew 批准。改为内联 PTY，私有管理器验证菜单、预览和变更边界。

## 适用范围

tool N/A 侧栏邮件服务，没有工具箱卡片。

dynamic N/A 无按结果内容动态展开的工具表单。

batch N/A 配置和版本逐项操作，无批转换。

database N/A 邮件存储由 Mailpit 使用，不提供数据库服务入口。

sql N/A 没有 SQL 连接、备份或还原向导。

project N/A 没有项目管理页。

dependency N/A 无依赖服务选择页。

drawer N/A 无连接抽屉，服务详情另验。

## 断言对应

core.entry MP.core.entry 首次进入 Email Server 下的 Mailpit，未选行即看到 Service，磁盘与界面同选 1.31.2。

core.failure MP.core.failure direct 占用 Web 端口连续两次拒启，释放后原行可启动并停止。

core.scope MP.core.scope 固定原版 Index.vue 对照正式 Module.tsx，复用 ServiceManager、VersionManager 和配置日志组件，Composition 只注入共享 sessions。

ui.frame MP.ui.frame 原版与原生全窗对照 800、1440 中文深色单行停止，1200 英文浅色双行次行运行，详情返回与侧栏收展见 frames。

ui.controls MP.ui.controls 空安装跳版本，安装后服务行出现，启动中按钮禁用，运行才显示收件箱，异常退出恢复启动。

ui.extras MP.ui.extras Index.vue 四页顺序一致，行菜单 PATH、Alias，版本 Static、Homebrew，无 Port、独立右键入口或状态底栏。

interaction.nested MP.interaction.nested 从常用配置改值立即保存，切原文读回 217，重存跳写，另验别名弹窗与覆盖取消。

files.write MP.files.write 导入只改草稿，另选目录导出后逐字节等于输入，原配置未动。

files.collision MP.files.collision 已有 mailpit-custom.conf 首次冲突取消保留 protected，再确认替换为完整导入内容。

panels.native MP.panels.native files 两类面板连续取消和重开定位，reveal、logs 在 Finder 核实配置与日志选中。

service.direct MP.service.direct external 从正式行按钮启动 PID 19643，回环 63942、63943 同属目标，停止后两者释放。

service.transition MP.service.transition 延迟两秒观察禁用，启动收据匹配 PID 9957，异常退出后新 PID 10042 可正常停止。

service.consumers MP.service.consumers 组 PID 6524、侧栏启停、Tray 关闭主窗后停止 9754、MCP 重启 3900 到 3913，浏览器接入 63506。

messages.error MP.messages.error 占用端口错误顶部 y=16 水平居中，仅一条，旧 notice-close 数量为零。

messages.lifetime MP.messages.lifetime 第一次手关，第二次等待 6.5 秒自动消失，异常退出手关后再等三秒不重放。

installations.first MP.installations.first 空偏好首扫先检查 1.31.2 选中，再手选 1.30.1；另验失效偏好、空安装与重开。

installations.coexist MP.installations.coexist 两套外部版本同屏按版本降序，实测换版 PID 5850；解析不到版本才离线回退，取消不重试。

installations.path MP.installations.path 私有登录 zsh 解析 mailpit 与 maillocal，前者命中目标 bin，别名执行返回 1.31.2。

installations.rows MP.installations.rows 横滚时 Alias 位移大于 20 pt，操作和服务列漂移小于 2 pt，另核对备注与命令菜单顺序。

versions.catalog MP.versions.catalog 实际发行目录 22 项首项 1.35.1，StaticVersions 区分读取失败与重试空结果，Brew 只查询 mailpit。

versions.change MP.versions.change 新装目标经 PoC 行运行，卸载取消保留 13439，确认后删除包并释放监听，数据库保留。

static.initial MP.static.initial 真实 0 B 首帧的 2 倍截图中横向填充 0 像素，另有仅收到 1 KiB 的组件反例。

static.partial MP.static.partial 真实下载 1% 时填充 3/412 像素，完成后核收据摘要，未用完成态替代中间态。

static.cancel MP.static.cancel 离页返回取消未发布，重试成功，另置 broken 缓存后重新获取 10549683 字节并核对摘要。

packages.partial MP.packages.partial 独立 core 元数据保留，缺失项及未信任 tap 分开处理，ManagerTable.blocked 在 installationKnown 为假时禁用安装。

packages.trust MP.packages.trust 单一官方配方无第三方 tap，私有管理器内联安装退出后重读，首次取消未卸载，确认命令限 homebrew/core/mailpit。

upgrade.preview MP.upgrade.preview 两个 keg 的升级与清理预览取消均无写入，公共用例覆盖 revision、同版、链接冲突和失效快照。

config.persist MP.config.persist 旧配置读取后恢复默认仅替换草稿，保存才与默认文件一致，外部修订冲突拒绝旧写入。

config.effective MP.config.effective 原文经常用页往返保留额外字段与等号，启动 Command 保留远程地址，PID 18022 实际监听修改后的双端口。

logs.rotate MP.logs.rotate 轮转追加多字节新行，取消保留字节，确认只清新文件，路径切换和 .out 轮转拒绝旧身份。

tasks.owner MP.tasks.owner Static 在离页时仍可取消，Brew 私有 PTY 离页再连，公共 Homebrew 探针合并同目标请求。

tasks.partial MP.tasks.partial StaticController 与 Homebrew 探针验证成功副作用保留，刷新失败单列且隐藏完成仅通知一次。

terminal.session MP.terminal.session 不同 namespace 的真实 console 不能互相恢复，模拟同句柄 alpha 退出时 beta 仍可用，Mailpit 内联会话可重连。

cache.restart MP.cache.restart 同根三次独立进程枚举两项，探测累计从 1/1 到 1/1 再到 2/1，未改项未重探。

wire.contract MP.wire.contract 静态注册走标准服务路由和专属 webUrl，停止时 null、运行时 URL，真实序列化与漂移负例通过，未引入动态注册代次。


## 9b6fae8d 共享静态表探针复核

post-static-consumer-independent 依据补记的影响计划，逐项比对 c39c72df、acbbfddc 起点和 3cca3746 冻结的双向断言。登记实现未改，CLOSED 证据引用、版本及文件内容与冻结记录一致，仅沿用下述已测路径。

mailpit.entry-rows 核默认版本与未改程序缓存。mailpit.dual-listener-inbox 核同一 PID 的双端口释放和占用重试。mailpit.config-log 核恢复仅改草稿、冲突拒写和旧日志身份失效。mailpit.releases 核离页取消、损坏缓存恢复、取消保留进程和确认保留数据库。mailpit.brew 核官方配方及取消预览无写入。原版 static-mailpit-版本 接管不在这些断言内。

本模块仍由 Packages::catalog 读取私有收据。installed 为真须有受管快照，卸载继续按原路径和身份核验。原版目录兼容分支未对本模块启用。核实本模块 StaticVersions 两例通过及回执摘要，外部行不再显示 Unmanaged 且卸载禁用。该探针不代表本轮重跑模块业务。

PARITY module.mailpit mailpit.brew post-static-consumer-independent APPROVED d67a7f1c84a52fde681f388fad01cd6a4224257c14e31c424e742bcfe09d2944

PARITY module.mailpit mailpit.config-log post-static-consumer-independent APPROVED 42903e143b9a2e55385d4e5e5fa443ea37f1ddd852a4cbe1d341527f30bbb6e9

PARITY module.mailpit mailpit.dual-listener-inbox post-static-consumer-independent APPROVED 75012d99738274294a80144e5e066cfa1933c4f0696dc43018171fb25c70090a

PARITY module.mailpit mailpit.entry-rows post-static-consumer-independent APPROVED 5f4b85f0f12e6f995813c78b8c7d88b14d8ed5df602c3512dd798806e241fa75

PARITY module.mailpit mailpit.releases post-static-consumer-independent APPROVED 29e41f5108ee343242a45f04fcac5fdacd9a9bfb537b473f2f93fb18b27dc173

补核 ConfigScrollbar 回执与当前探针摘要一致。共享探针使用 ClickHouse 实窗，短文、滚动和返回三帧滑块底缘距窗口底部均为 100.0 pt。此结果仅用于公共编辑器滚动条。

公共工具条变更与摘要复核见 [独立增量后审](file-tools-post.md)（/root/post）。
