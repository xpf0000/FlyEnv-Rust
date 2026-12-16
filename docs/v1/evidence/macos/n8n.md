# n8n · macOS arm64

原版 c39c72d 的[独立 Vue 窗口](original/n8n/README.md)共 52 帧。新版[44 帧清单](n8n/sha256.txt)由原生主窗口按显示点宽缩存。内容和操作均在临时根目录完成。证据只涉及当前模块与相关终端。

## 可复测命令

```sh
cargo test --offline --locked -p flyenv-n8n --lib
cargo clippy --offline --locked -p flyenv-n8n --tests --no-deps -- -D warnings
bin="$HOME/Library/PhpWebStudy/app/nodejs/v24.14.0"
FLYENV_TEST_N8N="$bin/lib/node_modules/n8n/bin/n8n" FLYENV_TEST_NODE="$bin/bin/node" cargo test --offline --locked -p flyenv-n8n --lib tests::real_n8n -- --ignored --nocapture
for name in N8NConfig N8NUsers N8nManager; do nsh test "tests/ui/$name.test.tsx" --target macos || exit 1; done
python3 -B tests/ui/verify-n8n.py --screenshots-dir "$(mktemp -d)"
```

- Rust 20 项通过，3 项显式隔离入口或子进程辅助默认忽略。Clippy 无警告。重置 7 例覆盖读锁、空闲连接、确认后变更、别名、非目标、干净 WAL 及停服残留的 WAL 配对。
- 真实 Node 和 n8n 2.13.2 由仅转发参数的临时脚本启动。清空父进程环境，独立 HOME、SQLite、回环 Web 和 broker 端口。首次启动 28545、扫描并应用后重启 28643，端口 54252 两次返回 /healthz 200，控制台 URL 正确，每次读出一行且目录与库的设备号及 inode 摘要相同，停服后可重新绑定，无嵌套库。最后在临时库执行重置。前轮 27194、27207 停服后带 4128272 字节 WAL 和 32768 字节 SHM 同样通过。早期测试有偶发停服 os error 1，改用现有监管器先向已核实成员发停止信号后未再现，保留长期重复启停观察项。
- NSH 配置 5、用户 7、版本管理 3 项通过。英文浅色 1200×800 与中文深色 900×800 两次均通过，覆盖服务启停、npm 精确版本安装及终端重挂、配置与常用、取消危险重置、扫描、用户菜单与表单、提交改名、日志、角色下拉和空态。窗口使用模拟 npm、服务和隔离 SQLite，实际服务另按上段运行。
- TypeScript、架构运行时和自测通过。桥接自测识别错误枚举，匹配 63 项 DTO 或枚举及 445 个模块方法。
- 待验真实 npm 全局操作、应用内代理、首次配置所有者的真实服务联调、MCP 与托盘。未连接真实账户，未处理第三方软件构建。其他命名数据目录和非默认 SQLite 路径不作同库保证。
- 共享 ManagedTask 提取后运行 python3 -B tests/ui/verify-ai-cli.py --language en --client codex --screenshots-dir OUTPUT，通过隔离安装请求、取消、会话及插件流程。
