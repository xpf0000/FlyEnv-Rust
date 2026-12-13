# macOS NodeJS .npmrc 验证

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[原版逐状态对照](original/node-npmrc/measurements.md) · [NCM1–4](../../modules/node-npmrc.md) · [后审](../../reviews/node-npmrc-post.md)

在 macOS arm64 运行 `python3 -B tests/ui/verify-node-npmrc.py --screenshots-dir "$out"`，指定临时输出目录。使用 8 个正常 App.tsx 窗口，英文浅色和中文深色各四次启动。临时 HOME、ZDOTDIR 及其默认应用根，未碰真实用户文件。独立 FLYENV_POC_HOME 不得读写登录用户的 .npmrc。

| 窗口 | 原文 | 八项 | 下拉 | 联动 | 草稿 | 保存 | 缺失 | 缺失常用 | 空文件常用 |
|---|---|---|---|---|---|---|---|---|---|
| 1200×800 English | [ini](node-npmrc/en-node-npmrc.png) | [common](node-npmrc/en-node-npmrc-common.png) | [select](node-npmrc/en-node-npmrc-select.png) | [linked](node-npmrc/en-node-npmrc-linked.png) | [draft](node-npmrc/en-node-npmrc-draft.png) | [saved](node-npmrc/en-node-npmrc-saved.png) | [missing](node-npmrc/en-node-npmrc-missing.png) | [missing-common](node-npmrc/en-node-npmrc-missing-common.png) | [empty-common](node-npmrc/en-node-npmrc-empty-common.png) |
| 900×800 中文 | [ini](node-npmrc/zh-node-npmrc.png) | [common](node-npmrc/zh-node-npmrc-common.png) | [select](node-npmrc/zh-node-npmrc-select.png) | [linked](node-npmrc/zh-node-npmrc-linked.png) | [draft](node-npmrc/zh-node-npmrc-draft.png) | [saved](node-npmrc/zh-node-npmrc-saved.png) | [missing](node-npmrc/zh-node-npmrc-missing.png) | [missing-common](node-npmrc/zh-node-npmrc-missing-common.png) | [empty-common](node-npmrc/zh-node-npmrc-empty-common.png) |

- 正式入口切 taobao，五项联动，保留注释和未知项。未保存时磁盘不变。未修改保存不换文件。按钮、取消勾选后立即保存、恢复原值及 Cmd+S 实际落盘。重开读取 node-common-config.json。外部修改后拒绝覆盖，保留草稿，取消重载原文不变，确认才读取外改。缺失文件切换常用保留底栏，四按钮禁用且没有写盘。空文件展示八项，再启用 disturl、选择 huawei 后验证 URL。
- `node --experimental-transform-types tests/architecture/node-npmrc.mjs` 验 56 项选项映射、带引号及行尾注释、含等号的自定义源、作用域、重复键、空白、CRLF。镜像选择只改草稿，保留未知源及注释，避免原版全局正则改到无关行。新启用项写有效 npm URL，立即更新共享草稿，导入不重置磁盘基线。
- `cargo test --locked --offline -p flyenv-application --test node_npmrc --test node_projects` 共 7 项通过。验证主目录与项目配置隔离、非默认根拒绝、未选择版本也可读、替代环境变量无效、限制路径、Finder 解析、空文件、权限、链接、修订、换行和原有项目路由。Node 用户配置不触发服务重启。
- 架构自测与运行时、fmt、应用和 Node 的全目标 Clippy、类型检查、nsh check App.tsx、node-project-documents 通过。PHP 常用页 3 项及 ShellNavigation 2 项通过。ohmyrust audit --json 仍返回 2，91 错误、69 警告，新增 npmrc 文件无命中。

保留文档操作失败时的重载按钮和放弃草稿确认。正常仅四按钮。旧版 PWS-CONF-STORE 类型尚未导入，未实测真实 Finder、系统文件面板与运行中用户项目。版本页接入后需复拍标签顺序。
