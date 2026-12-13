# macOS Node 项目 package.json

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[Vue 及样式对照清单](../../modules/node-package-updates.md) · [原版英文](original/lang-projects/original-en-node-package.png) · [原版中文](original/lang-projects/original-zh-node-package.png) · [18.3.1 隔离回环](original/node-updates.md)

## 源码和变更

原版 ProjectIndex 操作插槽、package.vue、scripts/index.vue、dependencies/index.vue 依次对应 Nodejs/Module.tsx、Package.tsx、ProjectPackage/Scripts.tsx 和 Dependencies.tsx。保留单张依赖表、原版列序、固定列宽及英文表头。按原版 nav 和两张 el-card 结构直接迁移，复用语义相同的 Tailwind 类。NSH Sheet、Scroll、Checkbox 和 Popover 代替原版 DOM、el-scrollbar、el-table 选择和 el-popconfirm。对照 Element Plus 默认 150 宽，英文 Yes 和 No、中文确定和取消。保留此前重读按钮供外改和错误重试，正常只在标题区悬停或聚焦时显示。

Rust 负责按已登记 ID 解析清单、读取受限 npm 配置、请求元数据和确认写回。Node 模块持有检查所有权。宿主发放会话号，抽屉销毁释放并中止网络，迟到回包不得重建。写前复核会话、文件身份、摘要、包名、分组和精确建议，成功后回读并核对已提交字节。沿用统一文件保存的换行和编码策略，保留未知字段顺序。无需安装项目依赖或运行 npm 脚本。脚本运行仍走独立受管 PTY。

## 回归输入

```sh
node tests/parity/original-renderer/node-updates-probe.cjs
cargo test --locked --offline -p flyenv-node -p flyenv-application --lib --test node_updates --test node_projects
python3 scripts/check-wire.py --write --self-test
python3 -B tests/ui/verify-node-updates.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-package.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-scripts.py --manager-bin "$PRIVATE_BIN" --screenshots-dir "$OUTPUT"
```

- 在 macOS arm64 上 Rust 18 个应用单测、6 个项目测试、1 个新路由集成测试和 19 个 Node 单测通过。桥契约 63 DTO/枚举、198 方法。测试经 AppContext 真实登记项目并向回环请求，核对作用域和默认源、可选包及 packageManager、忽略 peer、同组重复选择和虚假目标拒绝、未确认、越权路径、硬链接、同字节换文件、外改、重开失效会话、失败保留旧建议及旧请求不能清空新回执。
- 注册表查询最多 8 个并发，单包最多 16 MiB，整次 90 秒。未找到时先回退完整元数据，最多 4 轮。按原版实测保留 latest 的优先级、预发布回退和 deprecated。独立包请求失败不阻断其他成功结果，语法错误或非法私有源拒绝继续，避免向公有源发出私有名。默认数据根才能读取用户配置和相应认证，临时配置需单独指定源。项目和运行时配置不能展开用户环境密钥。网络仅接受 HTTPS 或回环 HTTP。
- 待核对 GitHub 语义标签、非常规版本声明、私有线上注册表认证、自定义代理和证书。与原版的差异还包括防止跨组或跨预发布标签误降级、拒绝不明确的重定向和个人凭证使用、检查不复用跨项目旧结果。既有全树质量问题未解除。

## 正式窗口与视觉复核

正常 App.tsx 英文浅色 1200×800 与中文深色 900×800。使用与固定原版相同的两条脚本、express 和 typescript 声明与初始建议。目录是新建的私有路径，侧栏为真实应用。自动请求每包一次，手动重新查询后全选再取消一行，确认框取消保持原文，确认只更新选中行并保留另一项。原有 package-lock.json 字节不变，没有创建 node_modules。

两个已登记项目同名包使用不同源路径。确认时外部修改，保留外部内容并提示重载。重载期间保持请求未返回，关闭后切项目，再放行先前请求，不污染当前项目。prod ^3.0.0 和 dev ~1.0.0 同名，目标 2.3.4 时只允许 dev 选中。后续检查 403 失败仍可应用先前成功的建议。

首轮文字断言通过，但独立审图发现主通知位于 Sheet 背后。第二轮已显示提示，提示容器挡住了重读按钮。将命中范围限于消息本身并为导航两端留空间，复测不预先关闭消息。首轮冷构建还遇到旧用例启动超时，构建就绪后复跑。

| 场景 | 英文浅色 | 中文深色 |
|---|---|---|
| 自动检查 | [en](node-package-updates/en-node-package.png) | [zh](node-package-updates/zh-node-package.png) |
| 悬停 | [en](node-package-updates/en-node-package-script.png) | [zh](node-package-updates/zh-node-package-script.png) |
| 部分选择 | [en](node-package-updates/en-node-package-selected.png) | [zh](node-package-updates/zh-node-package-selected.png) |
| 确认 | [en](node-package-updates/en-node-package-confirm.png) | [zh](node-package-updates/zh-node-package-confirm.png) |
| 保存后 | [en](node-package-updates/en-node-package-saved.png) | [zh](node-package-updates/zh-node-package-saved.png) |
| 外部更改 | [en](node-package-updates/en-node-package-conflict.png) | [zh](node-package-updates/zh-node-package-conflict.png) |
| 同名跨组 | [en](node-package-updates/en-node-package-duplicate.png) | [zh](node-package-updates/zh-node-package-duplicate.png) |
| 检查失败 | [en](node-package-updates/en-node-package-failed.png) | [zh](node-package-updates/zh-node-package-failed.png) |

另用正式窗口验证 [复制](node-package-updates/node-package.png)、缺文件、JSON 语法错误及重读恢复，pbpaste 与选中命令一致。脚本回归使用两份已装 Node 和独立临时 npm 前缀的 pnpm@9.15.9（仅测试工具，关闭安装脚本）。npm 10.9.9/Node 22.23.3 与 Yarn 1.22.22/Node 22.14.0 各自运行同名脚本；恢复原 npm 进程 PID 65790，重新运行得到 PID 65920。pnpm 9.15.9/Node 22.14.0 真实非零退出、命令被改拒绝、关闭时收回子进程均通过。[脚本行](node-package-updates/node-package-scripts.png) · [终端](node-package-updates/node-package-script-terminal.png)

## 工程检查

cargo fmt --all --check，cargo clippy --locked --offline -p flyenv-application -p flyenv-node -p flyenv-core --all-targets -- -D warnings，tsc -p . --noEmit，nsh check App.tsx，check-architecture.py --runtime 和 --self-test 通过。ohmyrust doctor 和 deps 退出 0。audit 和 gate --strict 退出 2，静态审计保持 91 错误和 69 警告，严格检查的 fmt、clippy 通过，测试在 120 秒超时，deny 和 machete 未通过。
