# OpenSearch 0.1.1 独立视觉后审 · macOS

**结论**　服务、配置、TLS 与日志共 30 对通过本次布局复核。版本页缺 Homebrew 的中英文两对均未通过，OSP05 保留待修。

2026-12-16，osp_visual。复核固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原版工作树干净。目标为 FlyEnv-Rust `dd12e27d` 上的 OpenSearch 工作树。对照[原版截图及布局](../evidence/macos/original/opensearch-plugin/shots/)、[迁移实测](../evidence/macos/opensearch-plugin.md)、[独立前审](opensearch-plugin-pre.md)与用户 ui-reference 六张公共 UI 参考图。

原版 plugins/opensearch/render 的 Index、Config、Logs 和公共 ServiceManager，分别对照 src/plugins/OpenSearch 的 Module、Config、Settings、lang 和公共 CommandMenu。复核 tests/ui/verify-opensearch-plugin.py 的操作与断言。仅查阅实窗证据，未自行启动应用或服务。原版摘要校验通过。NSH 首轮完整截图按去掉 original- 后的文件名配对，30 张摘要互异。英文浅色 1200×800 展开侧栏，中文深色 900×800 折叠侧栏，各 15 张。用 ImageMagick 并排查看窗口及服务行、常用区、通知细节。

## 逐态结论

| 画面 | 核对结果 |
| --- | --- |
| service-stopped、service-busy、service-running | 四页顺序、工具栏、七列表头和宽度、版本、截断路径与尾部动作对齐。忙时有旋转图标，停止和忙时均无面板入口，运行时绿色地球位于添加目录右侧。NSH 忙和运行图中光标仍在行内，浅色背景与灰勾来自 CommandMenu 的行悬停，原版有 row-hover-show。未据此推断 PATH 改动。 |
| config-yaml、config-jvm、config-log4j | 卡片头三个文件次序和选中状态一致。只有 YAML 有源码与常用切换，另两项直接保留两组文件工具。编辑器高度及行距接近，行号左边距、当前行底色、语法着色和缩略图有差异。YAML 夹具日志路径不同，NSH 多一条 HTTPS 设置供面板拒绝测试。 |
| config-common、config-running、tls-incomplete | 开关、说明、证书和私钥输入组、选择按钮、签发和停服提示均按 Vue 顺序。运行或证书字段为空时签发按钮禁用。中文窗口说明自然换行，英文长提示无裁切。NSH 输入组边框、暗色底色、焦点框与 Element Plus 有差异。 |
| tls-rejected | 首轮原版以无效 CA 触发词典提示，NSH 使用缺失文件 missing.crt，中文图仍显示英文系统错误。两个输入触发不同分支。原版 fork/OpenSearch/tls.ts 在校验证书前就读取文件，读取失败与 CA 校验失败须分开核对。 |
| tls-success、tls-result、config-updated | 中英文成功消息可读。初始化说明、长备份路径正常换行，目录按钮在工具栏上方完整可见。原版重新挂载后才显示新配置，NSH 在无草稿时直接重载并展示新签发的文件路径和 DN，具体证书及行数随夹具变化。 |
| log-service、log-empty | 主日志、行号、空文件路径下的本地化缺失提示及底部三个动作布局与禁用态对齐。原版和 NSH 均显示同一条 Node started 日志。 |

## 公共版本页遗漏

原版 `src/render/components/VersionManager/brew/index.vue` 与 `setup.ts` 区分有 BrewBin 且调用失败、完全未安装两种状态。前者显示位置和诊断。后者使用 `src/lang/{en,zh}/versionmanager.json` 的 noBrewFound，展示 Homebrew 官网、中英文安装文档及安装按钮。中文另提示完整安装 Homebrew-Core。按钮交给 installBrew，安装时使用公共终端，跨页重挂载，检查到 BrewCellar 后重新加载列表。

NSH 的 `src/components/VersionManager/ManagerContent.tsx` 转入 ManagerTable，缺包帮助仅有 MacPorts 分支。首张新增英文版本图被沙箱禁止执行已找到的 brew，返回 126 和 EPERM，不能计为未安装。同类验收应由共享版本页补上缺失与调用失败的区分，复用原版安装入口并以隔离终端验证，不在 OpenSearch 内另写安装器。

## 复拍

复核 `flyenv-osp-window.yAGnTruK` 目录的 32 张新图。逐一能与原版文件名匹配，16 张英文 1200×800、16 张中文 900×800，SHA-256 各不相同。对全部复拍图做总览，并对下列两组逐图复核。

- tls-rejected 已使用另一张 CA 与原密钥构成不匹配输入。中英文词典提示完整显示，另有 RSA 密钥要求，未挡住底部工具。缺失文件和非 CA 文件分别有独立脚本断言。此项通过。
- initial-no-brew 经屏蔽读取本机 brew 并断言未找到后，NSH 中英文均显示错误、英文系统说明和空表。原版两种语言均有安装文档及蓝色安装按钮。Homebrew 单源、主页和刷新在位，缺少安装说明、链接及动作。待修后以相同尺寸复拍，核验可点击、异常诊断及安装中切换页面。

## 范围

首轮截图中的服务、配置和日志操作均可见，无阻断布局问题。NSH 保留宿主侧栏、底栏和右下通知，原版独立夹具仅挂载当前插件侧栏且通知位于顶部。工具栏鼠标提示以及本机临时目录前缀不同。当前结论限于上述画面，不能据此关闭全部 OSP 验收项。

原版每种语言另有 13 张。未取得对应的 4 个 Homebrew 版本状态、5 个 Dashboards 进度与错误状态、开发模式提交及两条重启确认、TLS 签发中。版本页的单源显隐和 AppKit 重启选择有脚本断言，弹窗本身无同态截图。操作系统文件选择器、浏览器、托盘及 800 点窗口未在本轮视觉取证。
