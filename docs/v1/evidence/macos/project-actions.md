# 语言项目排序与打开目录 · macOS 后端

[独立前审 P2](../../reviews/project-and-service-rows-pre.md)。原版基线 c39c72d，Rust 基线 41a01f8，后端提交 3b00b12。此项验证两个共享请求。未打开真实 Finder、Terminal 或编辑器，未运行图形界面，未执行提权或修改用户配置。

## 排序

原版 `src/render/components/LanguageProjects/sort.vue` 以项目 ID 在完整列表定位，200 px 竖向滑杆的值为列表长度减一再减去下标，单项禁用，关闭时只有顺序变化才保存。查阅该组件历史和当前 `scripts/language-project-ports-test.ts`，后者包含 PID 和行交互断言，不能代替排序实测。

`moveProject({revision,id,index})` 中 index 为完整列表从零开始的最终位置。操作共用登记文件锁和文档修订检查，直接移动一条原始 JSON 记录，保留未知字段和私有文件授权数据。以相同位置提交不写文件。绕开变更项目运行设置的停启流程，项目运行状态继续由现有所有者持有。

临时数据根中用真实 Node 模块注册三个同目录、不同 ID 的项目，启动其中两个私有 sleep 进程。用 AppContext 路由将末项移到首位，再下移一位，核对两次运行状态、PID 和世代均保持。重开应用上下文后顺序一致。验证未知字段保留、原位置提交字节不变、无效 ID、旧修订、非法位置和额外路径参数被拒。初次运行先复现缺少 moveProject 路由，补齐后通过。

## 打开目标

对照 `src/render/util/Project.ts`、`src/main/core/IPCHandler.ts` 的 getOpenApps 与 handleOpenPathByApp、`src/fork/module/Tool/terminal.ts`，以及语言项目菜单和语言专属插槽。原版目录点击走 shell.openPath，Terminal 通过 AppleScript 定位目录，编辑器用固定 scheme 加 encodeURIComponent 处理路径。原生 `openProject({revision,id,target})` 仅从本模块登记读取路径，核对修订、ID、目录存在及规范路径。使用固定的 /usr/bin/open。Finder 和 Terminal 指定应用 bundle ID 并单独传入一个目录，避免写临时脚本。编辑器保持原版 URL 前缀和路径编码。成功表示打开请求得到接受，外部处理程序报错会向上传递。

所有项目可请求 Finder、Terminal、VSCode、PhpStorm、WebStorm 和 Sublime。ProjectRuntime 的 project_editor 默认关闭额外入口，按语言提供者声明允许 IntelliJ、GoLand、PyCharm、RubyMine 或 RustRover 中的一项。此处覆盖声明选项和拒绝其他选项，实际模块接线由主线验证。普通打开 Terminal 无运行项目、PID 管理或 sudo 行为。

使用隔离 ModuleRegistry、生产 AppContext 请求分发和共享操作，只在系统调用边界改为记录 Command。核对程序路径、参数数量、原版 scheme、中文、空格、引号、井号、百分号和 shell 字符。拒绝客户端路径、命令、菜单外目标、其他模块专属编辑器、缺失或已重定向的登记目录、未知 ID 和旧修订。模拟系统处理程序失败，错误照实返回。未确认真实 Launch Services 处理程序、终端定位结果或 IDE 窗口行为。

## 验证范围

- `cargo test --locked -p flyenv-application --test project_actions --test wire` 通过项目动作 3 项和桥接序列化 1 项。以 FLYENV_WIRE_SAMPLES 导出结果，调用 scripts/check-wire.py 的 validate，四个基线模块 node、golang、java、python 的两个操作均匹配共享 JSON。原模块直接验证 moveProject 和 openProject 的非法请求，成功打开样本经上述系统调用录参获得。TS 生成、完整 wire 自测和新接入运行时由主线复验。
- 变更 Rust 文件 rustfmt、core 库及应用两项测试的 Clippy 禁止警告、迁移检查及七项自测通过。ohmyrust 审计 language_projects 目录 90/100，已有 documents.rs 的两个布尔参数警告。独立树架构检查仍有基线 flyenv-js-runtime 的双清单识别问题，需在主线复验。
