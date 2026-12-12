# macOS 项目表与已安装表独立实现后审

**CHANGES_REQUESTED**。审查人 `/root/consul_impl`。原版 FlyEnv 固定 `c39c72d`，对照 `7945963..b710bf2` 和提交前的对应工作树，重点为 `e31d402`、`569b00a`、`01e8d66`、`d3f500d`、`b710bf2`。依据[行操作前审](project-and-service-rows-pre.md)和[项目环境前审](project-environment-pre.md)。本人参与过排序及打开目录 Rust 实现、部分项目测试和终端前审，这些部分不作独立批准。仅复核项目环境的现有文件绑定，生成、目录登记、shell 加载和独立抽屉工作包另验。

## P2 需修复的停止回归

原版 `src/render/components/LanguageProjects/index.vue:203–216` 调用行级 stop，`ProjectItem.ts:144–158` 用已登记 PID 与语言，`src/fork/module/LanguageProject/index.ts:47–65` 按启动身份确认进程树，均不要求原工作目录仍存在。`7945963` 行级操作仅传项目 ID。新 `ProjectRow.tsx:159` 将路径传入 Stop，`crates/core/src/language_projects/run.rs:185–193` 在调用原进程 owner 之前同时校验登记路径、目录存在和服务属性。

复现输入为一个正在运行的临时服务项目。保持登记不变，重命名工作目录，点击原行停止。按当前分支会提前返回 superseded，进程仍在。保留对原 ID、登记路径、服务属性、受管实例的校验，只在启动时要求目录存在。需补真实进程回归，证明错路径不会停、同一登记可停止、停止后 PID 消失、缺失目录不能启动。

## 已复核与保留项

- **P1、P3**。首审发现字符串主端口或混合类型附加项令整张表反序列化失败，失效主链接无说明，附加链接回调未复验成员。原版 `scripts/language-project-ports-test.ts:139–165,398–430,512–535` 覆盖损坏存档、无改动退出、纠正和成员检查。复核 `b710bf2` 的 `from_stored` 和 `stored_ports_tests.rs`，读视图用 0 表示无效值，保存仍严格校验，未修复的原始字段对其它行操作和非服务隐藏字段保留。ProjectPorts 区分缺字段与非法数组，ProjectLinks 在点击时复核当前成员并提供可聚焦警告。快编按 ID、revision 提交，非法输入保留，Esc 可撤销，选择器弹出时取消失焦提交，快编期间关闭更多入口。原版损坏字符串在新版显示为 0，需手工修复。
- **P2、E1–E4**。核对 `ProjectMenu`、`ProjectDocuments`、`ProjectFiles`、`Conf`、`documents.rs` 和 `project_actions.rs` 中的环境文件用例。项目环境与日志、自定义配置、启动 envFile 分开，按模块、登记 ID、固定文件路径读取，保存再核对文件身份和内容修订。缺失或受保护路径走只读状态，权限映射已补，打开不创建文件。未批准系统选择器隐藏文件、另存格式和真实 Finder。既有文件保存不要求重启。
- **S1–S3**。核对 `ServiceManager/{Index,Note,RowButton}.tsx` 和 `Installations.ts`。表行键含程序、安装目录、版本。停止的非当前行通过悬停或焦点显示启动，目标行显示处理中，独占和多实例按 provider 分流。备注内联编辑与窄窗详情保留。当前 `VersionPreferencesStore` 仍按 bin 存备注，同路径换版本可能沿用旧备注。更多仍是详情，环境与别名展示未覆盖写入菜单。按[分段范围](../modules/service-table.md)保持未完成，不能据本次审查批准 S1–S3 全部能力。
- **Bun**。原版 `src/fork/module/Bun/index.ts` 在最终目录执行 completions，失败为警告。核对 `569b00a` 的私有暂存、生成目标、改相对链接、收据比对和通用卸载搬移前后复核。仅本次生成且指向该程序的 bunx 可转换，未知文件或替换链接不能随包删除。参照[官方包回归](../evidence/macos/bun-deno-static.md)，Rust 已验证两包重开、私有 bunx 命令和移除，未写真实 shell 配置。

## 验证范围

独立树 Node 24.14.0 执行 `node --experimental-transform-types tests/architecture/project-ports.mjs`、`node --experimental-transform-types tests/architecture/node-project-documents.mjs` 均通过。曾直接传入 null、数字、字符串、对象和缺省附加项，旧 inspectPorts 抛 TypeError，修订后测试通过。此轮未占用主线 target，未重跑 AppKit 或归档安装。

复核[四窗口记录](../evidence/macos/project-rows.md)及临时批次 CIXEed62 的 `run.log`、`bun-menu.png`、`bun-environment.png`。原版[同状态记录](../evidence/macos/original/bun-deno/project-actions/README.md)和 AppKit 均为英文浅色 1200 × 800 点、两项 Bun 服务，实际回环端口不同。菜单的 13 项、顺序及约 232 × 463 大小相符。新版缩短链接列保留右侧操作，原版此宽度横滚 58。环境抽屉从 x=300 开始，路径、深色编辑区、四个工具均可见。四窗口先前轮次未传 ZIP。CIXEed62 已显示 Bun 安装，后续包含切页、卸载确认的合并步骤超过 30 秒，不能据此断定卸载成功或失败。仍需核对拆分步骤重试、鼠标双击、原生输入法、快编切换实际版本和端口、已安装表各消费者与完整视觉复验。
