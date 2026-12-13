# 项目编辑抽屉与运行中修改

macOS arm64、App.tsx，固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[Vue 和原始截图](original/lang-projects/README.md) · [行为清单](../../modules/language-project-editor.md) · [后审](../../reviews/language-project-editor-post.md)

## 重现

```sh
export FLYENV_TEST_NODE_A=/opt/homebrew/opt/node@22/bin/node
export FLYENV_TEST_NODE_B=/opt/local/bin/node
cargo test --locked --offline -p flyenv-core --lib language_projects
cargo test --locked --offline -p flyenv-application --test node_projects
cargo test --locked --offline -p flyenv-application --test node_running -- --ignored
python3 -B tests/ui/verify-language-editor.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-running.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-node-running.py --python /opt/homebrew/bin/python3.12 /opt/local/bin/python3.13 --screenshots-dir "$OUTPUT"
```

## 停服边界

- 修改前，运行中切换 isSudo 的注册会落盘，回归退出 101。修复后，六项 node_projects 通过。无效启动文件、对本用户无执行权限的 0601 文件、命令空字符、外部 PID 或 sudo 等失败不影响旧记录与进程。系统权限取当前用户，路径存在不足以代表可执行。仅改备注不启动额外探针。
- 独立复核要求覆盖解释器验证期间的并发写。测试在 verify 中模拟另一写入者改同一行备注，旧结果返回 conflict 但 PID 已丢失，退出 101。现在探测完再读 revision，冲突保留新备注和旧 PID，16 项 language_projects 回归通过。路径含冒号无法加入 PATH 在探测前拒绝。项目锁在等待进程时释放，停服期间的二次变更仍靠落盘校验和原登记匹配保护。
- node_running 对两套实际 Node 做 fullEdit 保存。真实命令可以启动但随后以 17 退出时，保留已提交记录，轮询服务终态验证错误及 PID 回收。短暂 Running 是真实可能的中间状态。校验绑定在停服前和实际重启时分别执行，避免两次操作间二进制变更。停服前不创建别名、日志或子服务。

## 上一轮公共控件集成复验

d17669a 后重跑 `python3 -B scripts/verify-workflow.py --screenshots-dir "$OUTPUT"`。首次 GitHub 请求超时，按本机代理并排除回环地址后，Nginx 1.28.0 真实下载、配置文件内容、HTTP 200 和响应正文、日志、服务停止、重开选择与备注、包来源和中文深色均通过。


## 实拍和交互

正式窗口隔离数据根与 HOME，原版同态 8 组，英文 1200×800 亮色、中文 900×800 暗色，输出为 2 倍尺寸。矩形断言容差 1 点，抽屉宽 550、内容 y=55、输入框左内距 32、高 42，命令框高 120。App.tsx 有真实导航，原版探针只保留侧栏占位。路径和版本来自测试数据。

| 页面 | 英文 | 中文 |
|---|---|---|
| node-add | [浅色](language-project-editor/en-node-add.png) | [深色](language-project-editor/zh-node-add.png) |
| node-edit | [浅色](language-project-editor/en-node-edit.png) | [深色](language-project-editor/zh-node-edit.png) |
| python-edit | [浅色](language-project-editor/en-python-edit.png) | [深色](language-project-editor/zh-python-edit.png) |
| golang-edit | [浅色](language-project-editor/en-golang-edit.png) | [深色](language-project-editor/zh-golang-edit.png) |
| node-nonservice | [浅色](language-project-editor/en-node-nonservice.png) | [深色](language-project-editor/zh-node-nonservice.png) |
| node-versions | [浅色](language-project-editor/en-node-versions.png) | [深色](language-project-editor/zh-node-versions.png) |
| node-file | [浅色](language-project-editor/en-node-file.png) | [深色](language-project-editor/zh-node-file.png) |
| node-ports | [浅色](language-project-editor/en-node-ports.png) | [深色](language-project-editor/zh-node-ports.png) |
| node-duplicate | [浅色](language-project-editor/en-node-duplicate.png) | [深色](language-project-editor/zh-node-duplicate.png) |
| node-environment | [浅色](language-project-editor/en-node-environment.png) | [深色](language-project-editor/zh-node-environment.png) |
| node-files | [浅色](language-project-editor/en-node-files.png) | [深色](language-project-editor/zh-node-files.png) |
| node-restored | [浅色](language-project-editor/en-node-restored.png) | [深色](language-project-editor/zh-node-restored.png) |

28 段窗口操作通过。取消、Escape、服务切换保留草稿、重复端口无写入、文件命令切换、多行原文、系统默认清空绑定、增删配置与日志、保存重开与附加端口清空均核验磁盘。初次连接超时，第二次发现 Erlang 旧占位重复，移除后修正控件 checked 返回字符串的测试断言。后续颜色和图标调整均重新运行。

另外两组窗口为实际可用屏幕的 3038×1868 图，不作同态尺寸比较。[Node 双版本](language-project-editor/node-running.png)、[拒绝错误编辑](language-project-editor/node-rejected-edit.png)、[Python 双版本](language-project-editor/python-running.png)、[拒绝错误编辑](language-project-editor/python-rejected-edit.png)。每组 11 段，Node 22.23.3 / 22.14.0，Python 3.12.12 / 3.13.3，验证 HTTP 返回、独立 PID、运行中无效保存后原服务和注册不变、组重启、关停和启动器清理。

七组 Node 回归通过。分别对 tests/architecture 下的 project-editor、project-ports、project-license、node-project-documents、node-project-runs、command-environment、scheduling 运行 `node --experimental-transform-types 文件名.mjs`。

## 联合验证

与 Erlang 同一工作树验证。cargo fmt --all --check、Clippy 对 flyenv-application、flyenv-core、flyenv-interpreters 的 --all-targets -- -D warnings、tsc -p . --noEmit、nsh check App.tsx、check-architecture.py 的 --runtime 和 --self-test、check-wire.py --self-test（63 类型、209 方法）、check-migration.py --original ../FlyEnv --self-test 均通过。

ohmyrust doctor 和 deps 通过，deps 报 16 组重复依赖。audit 初次 91 错误 70 警告，比上一基线多一项 run.rs 超过 800 行。只将同文件下的测试移入 run/tests.rs 后，16 项核心测试、核心 Clippy 和 fmt 重过，audit 回到 91 错误 69 警告，退出 2。ohmyrust gate --cwd "$PWD" --strict --json 退出 2，fmt 和 Clippy 通过，静态审计、deny、machete 失败，整仓 test 在 120 秒处超时。上述定向实测不能替代全仓通过。
