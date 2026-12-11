# Go 官方静态发行的真实安装

macOS arm64，在私有应用目录通过 Go 官方平台目录和摘要验证。测试使用本机已有 HTTPS 代理。首个 HTTPS 入口跳转的请求曾失败，重试改用 Go 官方目录指向的 Google 归档地址。

- 正式 AppContext 下载 Go 1.26.5。在收到真实归档字节后取消，确认没有版本目录与下载暂存。再次下载校验 SHA256，调用真实 `go tool compile -V`。重开扫描能定位同一二进制。拒绝未确认卸载，确认后撤下受管目录。
- Go 普通窗口选择 1.26.2，实际下载另一份官方归档。已安装标记、摘要、真实编译器与同一项目安装页路径均得到验证。以不接受连接的回环代理重开，静态表仍显示原安装。取消卸载保留二进制，明确确认后静态表恢复安装按钮。
- 使用缓存前核对平台文件名与摘要格式。窗口初次重开曾受慢网络拖住。保留官方平台目录的 15 分钟快照，读不到有效快照时向官方重新查询。传输使用共用的网络读超时与明确的取消操作。
- 提取 1.26.5 的 16,693 个条目并实际执行编译器。原有 Zip 解码及 TarXz 的路径、链接和重复文件拒绝仍通过。

```sh
FLYENV_TEST_GO_ARCHIVE=GO_1265_ARCHIVE cargo test --locked --offline -p flyenv-shared --lib archive:: -- --include-ignored
cargo test --locked --offline -p flyenv-application --test golang static_go_downloads -- --include-ignored
python3 tests/ui/verify-go-static.py --screenshots-dir OUTPUT
```

Windows/Linux 真机、独立后审、原版静态版本界面同状态对照继续验收。

[静态版本库](go-static-installed.png) · [正式已安装表](go-static-service.png) · [Go 官方归档及 SHA256](https://go.dev/dl/)
