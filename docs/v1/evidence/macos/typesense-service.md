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
