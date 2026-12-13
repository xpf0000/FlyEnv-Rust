# macOS NodeJS 版本管理实测

基准 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。[原版组件 34 图、调用与尺寸](original/node-versions/measurements.md) · [行为清单](../../modules/node-versions.md) · [前审](../../reviews/node-versions-pre.md)

## 官方归档与运行时

在 macOS arm64 执行下列命令。普通用例由子进程建立临时 HOME、独立 FLYENV_POC_HOME 与 FLYENV_DATA_ROOT。在线用例额外访问 nodejs.org，约需几分钟。Cargo 的 --offline 只限制 Rust 依赖下载。

```sh
cargo test --locked --offline -p flyenv-shared archive::
cargo test --locked --offline -p flyenv-node
cargo test --locked --offline -p flyenv-application --test node_versions --test node_tools
cargo test --locked --offline -p flyenv-application --test node_versions official_archive_and_receipt -- --ignored --nocapture
```

- 线上目录解析出 527 个不同版本。以损坏缓存开始，重取 24.14.0 官方 macOS arm64 归档，与官方 SHASUMS256.txt 的 SHA-256 `448f01d4dfa5a21d280cfbacf00abc22b51aad52f38db0f4886e0e5d00df541d` 一致。并行 22.14.0 单独取消，未影响另一版本。同版本重复请求被拒。实际输出 node v24.14.0、npm 11.9.0、npx 11.9.0、corepack 0.34.6。测试中没有编译 Node。
- 首轮在线 135.23 秒，随后以 FLYENV_TEST_NODE_ARCHIVE 指定同一份官方压缩包，14.70 秒完成复跑。复跑先预热已装缓存，安装和移除后通过 load 读回正确列表。实际写入隔离 PATH，绑定时拒绝卸载，解绑后移除。重装保留压缩包修改时间，使用第一次确认的身份删除第二次安装被拒，最终目录无残留。
- 归档只恢复 npm、npx、corepack 的指定相对链接。其他格式保持原安全约束。覆盖前缀逃逸、重复路径、硬链接、损坏数据、目标改向、非可执行文件、发布后解析和临时目录回收。持有目录独占锁后只回收带专用标记的未完成安装，保留隔离中的卸载目录。
- 旧根 app/nodejs/vX 作为只读来源，支持 env/node 指向 vX 或 vX/bin。旧目录被同名普通文件占用时单独报告，当前列表和远端仍能读取。归档每次都重新验摘要。同一进程内复用官方摘要，新进程必须联网复核。缓存文件本身不能证明发布者身份。

## fnm、nvm 和项目

- node_manager_sessions 使用真实受管 PTY 和临时 fnm、nvm、brew、port、curl 命令替身。验证找不到工具、脚本入口、探测路径优先级、空列表 N/A 与 N/A *、首次安装、异常退出、命令拼接、取消、重挂、传递进程代理和清除 PREFIX。未执行远程安装脚本、真实 sudo、停用系统包或修改个人配置。
- macOS 应用从 Finder 启动时可能缺少包管理器路径，显式管理器请求补查已定位的包管理器目录。NVM_DIR 有效时优先，自定义目录与执行命令保持一致。brew 的 nvm 兼容 libexec 脚本，未创建个人目录。显式 fnm 探测结果改变才推进安装清单修订号，普通全量扫描仍不运行管理器。
- 复核同号不同路径的两个版本。服务进程、新建项目、package 脚本占用时阻止卸载，卸载中阻止新启动，子进程退出后可重试。未选择解释器的服务按启动环境中的 PATH 登记实际 Node。外部 Terminal 只验证派发，不能把用户独立终端当作受管子进程。
- 暂未验证真实 fnm 或 nvm 在线装卸、应用级代理与原版设置导入。代理测试只覆盖进程环境继承。MacPorts 安装工具前会明确列出停用 libuuid 的操作，只有用户确认后才交给管理器。

- 另用本机 fnm 1.39.0、nvm 0.40.1 和官方 v22.14.0 Node 副本在私有目录设默认值并读回。两组测试各 2 项通过，使用下列环境。运行前将 ARCHIVES 设为含两份 node-v{22.14.0,24.14.0}-darwin-arm64.tar.xz 和已解包 22.14.0 的私有目录。新建 OUTPUT 保留本次截图。

```sh
export FLYENV_TEST_FNM_BIN=/opt/homebrew/bin/fnm FLYENV_TEST_NVM_SCRIPT=/opt/homebrew/opt/nvm/libexec/nvm.sh
export FLYENV_TEST_NODE_BIN="$ARCHIVES/node-v22.14.0-darwin-arm64/bin/node"
export FLYENV_TEST_NODE_ARCHIVE="$ARCHIVES/node-v24.14.0-darwin-arm64.tar.xz"
cargo test --locked --offline -p flyenv-application --test node_tools --test node_versions -- --include-ignored --nocapture
python3 -B tests/ui/verify-node-versions.py --download --archives "$ARCHIVES" --screenshots-dir "$OUTPUT"
```

## 正式窗口

App.tsx 在 1200×800 英文浅色、900×800 中文深色各实际启动、重开。以私有版本目录和目录缓存进入，24.14.0、22.14.0 走已验归档和线上官方摘要。实际验证首版 PATH、切换、清空、重新选择、取消和确认卸载。在线取 25.8.0，中间创建竞争目录，发布失败且保留原文件。重开后用隔离缓存中不存在的 25.8.9999 验真实 HTTP 失败。管理器显示、默认、切页恢复、取消、设置还原用真实 PTY 和临时命令替身。两语言安装器拦截 curl，无系统变更。第三次英文复测时 NSH 因源文件变化断开，第四轮独立重跑 42 图全部通过。

| 场景 | 英文 | 中文 |
|---|---|---|
| FlyEnv | [catalog](node-versions/en-node-versions-catalog.png) · [list](node-versions/en-node-versions.png) · [hover](node-versions/en-node-versions-hover.png) · [search](node-versions/en-node-versions-search.png) · [progress](node-versions/en-node-versions-progress.png) · [occupied](node-versions/en-node-versions-occupied.png) · [failed](node-versions/en-node-versions-failed.png) | [catalog](node-versions/zh-node-versions-catalog.png) · [list](node-versions/zh-node-versions.png) · [hover](node-versions/zh-node-versions-hover.png) · [search](node-versions/zh-node-versions-search.png) · [progress](node-versions/zh-node-versions-progress.png) · [occupied](node-versions/zh-node-versions-occupied.png) · [failed](node-versions/zh-node-versions-failed.png) |
| fnm | [missing](node-versions/en-node-versions-fnm-missing.png) · [source](node-versions/en-node-versions-fnm-source.png) · [installer](node-versions/en-node-versions-fnm-installer.png) · [list](node-versions/en-node-versions-fnm.png) · [hover](node-versions/en-node-versions-fnm-hover.png) · [running](node-versions/en-node-versions-fnm-running.png) · [finished](node-versions/en-node-versions-fnm-finished.png) | [missing](node-versions/zh-node-versions-fnm-missing.png) · [source](node-versions/zh-node-versions-fnm-source.png) · [installer](node-versions/zh-node-versions-fnm-installer.png) · [list](node-versions/zh-node-versions-fnm.png) · [hover](node-versions/zh-node-versions-fnm-hover.png) · [running](node-versions/zh-node-versions-fnm-running.png) · [finished](node-versions/zh-node-versions-fnm-finished.png) |
| nvm | [missing](node-versions/en-node-versions-nvm-missing.png) · [source](node-versions/en-node-versions-nvm-source.png) · [installer](node-versions/en-node-versions-nvm-installer.png) · [list](node-versions/en-node-versions-nvm.png) · [hover](node-versions/en-node-versions-nvm-hover.png) · [running](node-versions/en-node-versions-nvm-running.png) · [finished](node-versions/en-node-versions-nvm-finished.png) | [missing](node-versions/zh-node-versions-nvm-missing.png) · [source](node-versions/zh-node-versions-nvm-source.png) · [installer](node-versions/zh-node-versions-nvm-installer.png) · [list](node-versions/zh-node-versions-nvm.png) · [hover](node-versions/zh-node-versions-nvm-hover.png) · [running](node-versions/zh-node-versions-nvm-running.png) · [finished](node-versions/zh-node-versions-nvm-finished.png) |

## 工程验证

- cargo test --locked --offline 在 macOS arm64 通过 431 项，忽略 100 项，按每个目标末次汇总计数。NSH 的 PhpCommon、PhpExtensions 和 ShellNavigation 共 8 项通过。nsh check App.tsx、tsc -p . --noEmit、node --experimental-transform-types tests/architecture/node-versions.mjs、check-architecture.py --runtime 和 --self-test、check-wire.py --self-test 通过，63 DTO/枚举及 195 方法。NSH 保留现有字体及 Tokens 警告。
- ohmyrust 首次新增不可达宏和复制密度报告。改为返回错误、按所有权转移版本号和回执后，cargo fmt --all --check、四包 clippy --all-targets -- -D warnings、node_tools 和 node_versions 追加用例复跑通过。ohmyrust doctor 和 deps 退出 0，audit 退出 2，恢复前次 91 错误、69 警告。gate --strict 退出 2，fmt、clippy 通过，内置测试超时 120 秒，静态审计、deny 和 machete 未过。machete 指向 mailpit、meilisearch、apache。没有放宽全树门禁。
