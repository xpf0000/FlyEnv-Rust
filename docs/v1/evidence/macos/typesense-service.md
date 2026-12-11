# Typesense 本地索引与服务

原版共享 INI、两种版本来源、启动参数及盘上实际发行版见[固定原版前审](../../reviews/typesense-service-pre.md)。本次接通 macOS/Linux 的已安装服务、组和托盘目标、配置编辑及日志。实机平台为 macOS arm64。

## 配置与所有权

新数据根沿用 API 8108 和 peering 8107。两个地址默认 127.0.0.1，CORS 默认关闭。配置可使用不同的非特权端口。启动前绑定检查两个地址，运行后分别确认套接字归属选中进程，使用公开 /health 和带密钥的 /debug 核对实际版本。普通服务行允许明确切换，具名启动组遵守现有运行版本身份。正常停止向受管进程组内的服务 PID 发送 SIGINT，等待索引关闭，随后清理监管进程。

每个应用数据根独占 typesense 目录。首次生成的 256 位随机 API 密钥仅写进权限 0600 的 typesense-server.ini；启动快照同样是 0600。现有配置沿用其密钥。编辑器使用占位符保留已有值，删除并输入新密钥、保存后生效。普通读、保存响应、模板和 UI 另存均使用掩码；配置导入沿用本机密钥。操作员可从编辑器的定位操作访问真实文件。子进程 argv 只传配置及日志目录，探针经已验证的连接以请求头传密钥。启动日志保存发行版本与启动阶段/错误码。任意子进程 stdout/stderr 进入未链接的私有文件，避免失败时程序回显整份 INI。服务日志和可选的访问日志由引擎写入，清空时重新核验确认所对应的文件身份。

服务在私有数据根内按 server.data-dir、顶层 data-dir、默认 data 依次解析。每个非空索引需要本服务建立的版本记录。更换发行版时为其指定独立空目录；未知索引、多重外部链接和越界路径保留原样并报错。带空格的目录和现有兼容验证均有实跑。支持本地 API/peering、CORS、访问/搜索日志和线程数选项。外部集群、外部用户自定数据根、现有生产索引迁移、在线获取/安装/卸载、原版静态与 Homebrew 来源表、外部模型和 MCP/Podman 尚待专项验收。官方版本下载页面可以从服务表打开。

## Rust 公开路由

```sh
export FLYENV_TEST_TYPESENSE_BINS="$HOME/Library/PhpWebStudy/app/typesense/29.1/typesense-server:$HOME/Library/PhpWebStudy/app/typesense/30.2/typesense-server"
cargo test --locked --offline -p flyenv-application --test typesense_service -- --include-ignored --nocapture
```

实际使用 --no-run 链接同一测试，复制其可执行后由 macOS sandbox-exec 运行，策略为 `(version 1)(allow default)(deny network-outbound)(allow network-outbound (remote ip "localhost:*"))`。两项通过，退出 0。首次绕过 macOS 的 /var 与 /private/var 路径别名使用 TMPDIR=/private/tmp，随后将候选失败夹具根也规范化。夹具密钥未写入命令行、截图或工程日志。

| 发行版 | API / peering | 首次启动 PID | 应用重开后 PID |
| --- | --- | --- | --- |
| 29.1 | 64958 / 64959 | 73403 | 73973 |
| 30.2 | 64958 / 64959 | 74214 | 75084 |

两版 --version 于私有空目录返回 1，并提供对应真实 banner。每个服务在私有索引实际创建集合、写入文档并执行搜索。无密钥或错误密钥返回 401。任一端口被占用时，候选重启返回 listen，原 PID 继续提供有凭证的搜索。使用选中发行版的真实版本探测、启动时将配置回显到 stderr 后故意退出 41 的夹具复现迟发失败，错误中保留退出状态，先前发行版重新启动并从原索引返回文档。正式启动日志不含密钥。正常进程退出、再打开同一根后索引内容与凭证保持，两个监听在停机后均已释放。另验证配置冲突、不同 INI 区的旧有密钥和 CRLF 保持、外部地址/路径拒绝、访问日志轮换后清空旧身份失败并保留新文件。

## 普通应用窗口

```sh
python3 tests/ui/verify-typesense.py \
  --server "$HOME/Library/PhpWebStudy/app/typesense/29.1/typesense-server" "$HOME/Library/PhpWebStudy/app/typesense/30.2/typesense-server" \
  --screenshots-dir /tmp/flyenv-typesense-native-accepted
```

两次从 App.tsx 的正常侧栏进入，共八段 AppKit 操作通过，进程退出码 0。运行表显示两个已安装真实发行版，配置编辑器只显示密钥掩码。每版独立选择，在 UI 输入相对索引目录和回环端口，保存配置、启动服务，实际对私有 API 发起无凭证与经授权请求。窗口显示真实服务与访问日志。先停再启后，已索引文档仍可搜索。测试按归属检查两监听并确认最终释放。

| 窗口选择 | API / peering | 启动 / 重启后 PID | 重新搜索 |
| --- | --- | --- | --- |
| 29.1 | 50825 / 50826 | 81823 → 82592 | narwhal 29.1 |
| 30.2 | 50825 / 50826 | 83508 → 84048 | narwhal 30.2 |

[服务列表](typesense-service.png) · [配置编辑器](typesense-config.png) · [引擎日志](typesense-server-log.png)

冻结 720370a 的公开路由从默认临时目录再次编译运行，两项通过，退出 0。API/peering 为 49970/49971，29.1 PID 78145 → 78677，30.2 PID 78946 → 79467。TS 类型检查、模块 Clippy（-D warnings）、架构声明及 runtime、自测、wire 自测（39 DTO/枚举、65 专属方法）、迁移清单及其 7 项自测均通过。ohmyrust doctor/deps 均退出 0。全仓 audit 返回 2，共 80 个 error、15 个 warning；其中本模块有两个布尔参数样式 warning。严格 gate 尝试重编全工作区，在共享卷低于 850 MiB 时中止（143），未计为通过。

## 首次启动失败的空目录

独立审查发现，探测为 29.1 但实际前台退出 41 的候选会在尚无索引的空目录留下发行版标记，从而阻止之后选择真实 30.2。现在仅对本次首次启动新建的标记保留打开的目录和文件句柄。失败后先等候子进程退出；只有目录仍有原身份、除标记外为空，且标记的 inode、内容和唯一链接均未改变时才清除。先前已经存在的版本标记始终保留。

模块单测覆盖空目录、部分数据库、新 inode 同内容、原 inode 内容被改、额外硬链接、目录被替换六种结果。公开 AppContext 用例还验证了空目录中**原有**标记在退出 41 后保留。macOS 禁止非回环外发的真实集成共 3/3 通过，退出 0。API/peering 为 54437/54438；29.1 的 PID 90933 → 91460，30.2 的 PID 91683 → 92191。两发行版迟发失败回滚时均确认新目录恢复为空，已有文档可继续搜索。模块全目标 Clippy 退出 0。
