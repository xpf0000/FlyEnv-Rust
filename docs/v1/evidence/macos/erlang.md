# Erlang 正式入口和版本管理

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，macOS arm64。对照 [Vue 及原始数据](original/runtime-pages/README.md)、[行为去向](../../modules/erlang.md)、[独立复核](../../reviews/erlang-post.md)。两套开发窗口使用隔离 HOME 与数据目录。测试程序取已安装的可执行文件，版本管理器写操作全部在临时目录。

```sh
python3 -B tests/ui/verify-erlang-projects.py --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-erlang-catalog.py --screenshots-dir "$OUTPUT"
cargo test --locked --offline -p flyenv-interpreters --test discovery -- --include-ignored --nocapture
cargo test --locked --offline -p flyenv-application --lib --test interpreter_projects --test project_actions --test node_projects
```

## 真实运行

17 段通过。默认读取 /opt/homebrew/opt/erlang@28/bin/erl 和 /opt/local/bin/erl，以实际路径去重。两个非分布式 ERTS 16.4.0.6 和 15.2.5 运行在 127.0.0.1 随机端口，HTTP 核对运行版本、根目录、工作目录、环境和 PID。实例一重启 2363 → 2558，实例二保持 2376。单独停止实例一时实例二继续响应。再启动后导航到 Nginx，经侧栏确认退出，检查 PID、回环端口和启动器清理。中文重开，从未进入项目页的侧栏启动得到 3667 与 3670，停服还原第二个非服务项目。

真实私有 profile 下从服务页选择、编辑 Local、设置 PATH、创建 erltest，检查临时 .zshrc、.bashrc 和链接，别名实际返回 16.4.0.6。保存项目时仅确认隔离目录。扫描目录弹窗实际打开关闭，系统选择器、真实托盘点击和旧数据导入待验。

| 原生窗口 | 英文 1200×800 | 中文 900×800 |
|---|---|---|
| list | [浅色](erlang/en-erlang-list.png) | [深色](erlang/zh-erlang-list.png) |
| menu | [浅色](erlang/en-erlang-menu.png) | [深色](erlang/zh-erlang-menu.png) |
| service | [浅色](erlang/en-erlang-service.png) | [深色](erlang/zh-erlang-service.png) |
| homebrew | [浅色](erlang/en-erlang-homebrew.png) | [深色](erlang/zh-erlang-homebrew.png) |
| macports | [浅色](erlang/en-erlang-macports.png) | [深色](erlang/zh-erlang-macports.png) |

另见[目录](erlang/en-erlang-directories.png)、[别名](erlang/en-erlang-alias.png)、[运行](erlang/en-erlang-running.png)、[日志](erlang/en-erlang-log.png)。原版用内存注入两行 PATH，实测第二行没有注入系统 PATH。Homebrew 有真实升级元数据分支的独立响应夹具，显示已装版本和更新态。原版页面侧栏只留位置，新版完整显示导航。

## 包管理器

系统只读核对 `brew search -q --formula '/^erlang@[\d\.]+$/'` 有 @26、@27、@28、@29，`brew info --json --formula erlang erlang@28` 基础包 29.2 未安装，@28 可用 28.5.0.10、已装 28.5.0.6。与模拟器版本分开。运行 `port search --name --line --regex '^erlang[0-9]*$'` 有 erlang 27.3.2，分类 lang erlang，描述符合。索引提示超过两周，没有更新。

另跑 10 段正式窗口隔离 PTY，确认对话框取消不发送命令，安装和卸载后目录及可执行文件列表刷新。用临时受控命令模拟软件变更，未执行真实系统包写入。MacPorts 保持真实探针结果，clean 失败退出 23，后续卸载被抑制，重试成功。原安装路径状态未变。

[brew-install](erlang/erlang-brew-install.png) · [brew-pty-install](erlang/erlang-brew-pty-install.png) · [service-install](erlang/erlang-service-install.png) · [brew-uninstall](erlang/erlang-brew-uninstall.png) · [brew-pty-uninstall](erlang/erlang-brew-pty-uninstall.png) · [service-uninstall](erlang/erlang-service-uninstall.png) · [port-clean-failed](erlang/erlang-port-clean-failed.png) · [port-retry](erlang/erlang-port-retry.png)

discovery 三项、application 18+1+5+6 项通过，包括缓存重开命中、失败重试、目录变更后冷启动、并行刷新和项目身份。联合检查见[语言编辑器记录](language-project-editor.md)，全仓严格门仍失败。
