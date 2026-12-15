# RustFS 官方预编译包 macOS 验证

固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。独立 reviewer `rustup_page` 在 macOS arm64 查询原版 RustFS 版本目录，并真实运行其两份官方 arm64 资产。GitHub 标签名没有 `v`，每条 URL 内的 `latest` 是该标签内的文件名。同标签、同架构的 `-v<版本>.zip` 替代文件具有相同官方 SHA-256。每个版本保留一份 ZIP；两次验证的临时解包、凭据、数据和日志已清理。 [RustFS 官方发布](https://github.com/rustfs/rustfs/releases) [RustFS macOS 文档](https://docs.rustfs.com/en/installation/macos)

| 原版目录 | 标签与文件 | ZIP 字节 | SHA-256 | macOS 实机 |
| --- | --- | ---: | --- | --- |
| mac/arm | [1.0.7 rustfs-macos-aarch64-latest.zip](https://github.com/rustfs/rustfs/releases/download/1.0.7/rustfs-macos-aarch64-latest.zip) | 100487074 | `4b8c7cf06c9b1c640bf48efdb92f0ab6857cac2836f591f3642c81d2d2f0813f` | 根目录仅 `rustfs`，257253136 B，Mach-O arm64，`--version` 首行 `rustfs 1.0.7` |
| mac/arm | [1.1.0-preview.1 rustfs-macos-aarch64-latest.zip](https://github.com/rustfs/rustfs/releases/download/1.1.0-preview.1/rustfs-macos-aarch64-latest.zip) | 264323221 | `4f216c440bf1524f89ca0383723cdef78a8dbbc27fc843941194abb45c6b68a0` | 根目录仅 `rustfs`，889691208 B，Mach-O arm64，`--version` 首行 `rustfs 1.1.0-preview.1`，其构建详情 `git tag` 字段为空 |
| mac/x86 | [1.0.0-beta.10-preview.1 rustfs-macos-x86_64-latest.zip](https://github.com/rustfs/rustfs/releases/download/1.0.0-beta.10-preview.1/rustfs-macos-x86_64-latest.zip) | 68957289 | `3028dde219dd82b257bda453ad991fb73e4e053d3b10f7b202e4297d3ac56471` | 仅官方精确资产元数据，未下载、未运行 |

两份 arm64 压缩包的根目录只有原生可执行，均无独立 LICENSE 或 NOTICE 成员，发布材料应按所选官方标签的 Apache-2.0 授权文件确认。 [1.0.7 许可证](https://github.com/rustfs/rustfs/blob/1.0.7/LICENSE) [1.1.0-preview.1 许可证](https://github.com/rustfs/rustfs/blob/1.1.0-preview.1/LICENSE)

## 实际运行

| 断言 | 1.0.7 | 1.1.0-preview.1 |
| --- | --- | --- |
| 启动时同时绑定两个独立 `127.0.0.1` 监听，PID 验证 | 55351 / 55352，进程拥有两端口 | 55386 / 55387，进程拥有两端口 |
| S3 `/health`、`/health/ready`、带签名的 ListBuckets | 均 200 | 均 200；冷启动曾在 `/health` 已 200 时短暂返回 ready 503，随后 200 |
| 不带授权、错误 SigV4 签名 | 均 403 | 均 403 |
| Console `/` 普通 GET 与仅 `Accept: text/html` | 两者 403，返回 S3 XML | 两者 404 |
| Console `/` 浏览器导航请求并验证真实界面 | 302 `/rustfs/console/`，跟随后 RustFS HTML 200 | 302 `/rustfs/console/`，跟随后 RustFS HTML 200 |
| 创建私有 bucket、写读对象、重开保留 | 通过，真实目录生成 `.rustfs.sys` 和测试 bucket | 通过，真实目录生成 `.rustfs.sys` 和测试 bucket |
| Console 关闭后重启和健康检查 | 同代次仅 S3 监听，仍可读对象 | 同代次仅 S3 监听，仍可读对象，stdout/stderr 可均为零字节 |
| 前后两个进程使用 SIGTERM 正常退出 | 两次退出 0，监听随后关闭 | 两次退出 0，监听随后关闭 |

两版均在含空格、中文和单引号的独立安装及数据目录启动，传单字面 `server .`，cwd 为选择的数据目录。Access/Secret 文件原始输入为相对于真实 bin 的路径，在启动边界归属到 bin 父目录并传绝对文件路径。密钥内容只写入私有权限的测试文件，通过环境变量传文件位置；运行 argv 中没有凭据。shell 环境清理，macOS sandbox 只允许两个独立回环入站端口，关闭 Console 的第二阶段只允许 S3 端口；禁用网络外发并限制写权限到私有根。没有设置 disk check 绕过。上游源码公开行为与实测对应。 [Console 配置](https://docs.rustfs.com/en/administration/console) [状态接口](https://docs.rustfs.com/en/operations/status-check) [环境与命令行](https://docs.rustfs.com/en/reference/cli)

## 大归档安装取消

独立后审在 macOS arm64 调用 RustFS 实际安装 provider，使用已签验的 1.1.0-preview.1 官方 ZIP。暂存二进制解出 9,860,413 字节时取消，约 8 ms 进入 `Cancelled`。检查暂存目录、安装目录、收据均未留下，既有文件保留。用原缓存重试后验证官方包和受管收据，随后正常卸载。共享测试 `cancels_during_a_single_large_archive_entry` 分别覆盖 ZIP 和 TAR.GZ，要求取消时已写入真正的文件内容且暂存树清理。每块继续使用现有任务取消检查，条目路径、长度和 ZIP 校验仍由原解包器验证。

## 复跑步骤

1. 使用表中与机器架构相符的标签下载 ZIP。用 `shasum -a 256` 核摘要、`unzip -l` 核唯一根成员、`file` 核 Mach-O 架构、实际 `rustfs --version` 核首行身份。创建独立临时根及私有安装、数据、`HOME`、`TMPDIR`，使用 `mktemp -d` 和 `umask 077`。两版各自从空目录起跑。
2. 用系统 socket 临时分配两个不同 `127.0.0.1` 端口，在私有安装子目录创建两份假凭据文件。实际启动为私有 `cwd` 执行受验证 `rustfs server .`，显式配置 `RUSTFS_ADDRESS`、`RUSTFS_CONSOLE_ADDRESS`、`RUSTFS_CONSOLE_ENABLE=true`、`RUSTFS_REGION=us-east-1`、`RUSTFS_ACCESS_KEY_FILE` 和 `RUSTFS_SECRET_KEY_FILE`。两个路径以真实 bin 父目录为基准解析。`sandbox-exec` 用 `(deny network*)`，`(allow network-inbound (local ip "localhost:<API>") (local ip "localhost:<Console>"))` 及限制私有根的写权限。用 `lsof -nP -a -p <pid> -iTCP -sTCP:LISTEN` 显示并核对精确的两个地址；启动时捕获 stdout 与 stderr。
3. `/health` 和 `/health/ready` 都正确才继续验证。Console 根请求同时传 `Accept: text/html,application/xhtml+xml,*/*;q=0.8`、`User-Agent: Mozilla/5.0`、`Sec-Fetch-Mode: navigate`、`Sec-Fetch-Dest: document`。核对 302 的站内 `/rustfs/console/` 和后续 RustFS HTML 200。普通无浏览器头的根响应只用于对照，不作为健康结论。
4. 以 `curl --aws-sigv4 'aws:amz:us-east-1:s3' --user "$fixture_access:$fixture_secret"` 或 Python 标准库签名访问隔离端口。列表需 200，错误凭据与匿名需 403。用 path-style `PUT /<私有临时桶>` 和 `PUT /<私有临时桶>/<对象>` 写测试字节，随后同一对象 GET 应与写入字节相同。SIGTERM 并等待，核验两个监听关闭；保留同一数据目录用 `RUSTFS_CONSOLE_ENABLE=false` 重启，核验仅 S3 监听、认证与对象字节一致，再停止和清理私有根。

正式 Native Shell AppKit 冷下载、安装、失败恢复、配置保存、实际打开浏览器、托盘/MCP 路由、受管卸载和 Intel 仍需独立证据。两版未互用数据卷，也未验证显式非回环、TLS 或外部 KMS。 [原版独立前审](../../reviews/rustfs-pre.md)
