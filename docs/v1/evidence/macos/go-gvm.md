# GVM 正常窗口验收

macOS arm64，真实 GVM 1.0.22。独立临时根中的实际管理器与 Go 归档由 [固定原版测试](../../reviews/go-projects-pre.md) 的夹具准备。两份归档的 SHA256 均与 Go 官方发布值一致。

- 首窗口从 Go 的 GVM 标签安装 1.26.2 和 1.26.5。取消确认不会创建目标。确认后的终端和退出状态来自真实 GVM，两条记录随操作完成更新，共用已安装列表也会刷新。
- 两次设置默认后，实际新 Bash 通过 GVM 初始化执行的 `go version` 与所选版本一致。每次默认文件与对应 stock GVM 环境逐字节相等。
- 注入已不存在的 GOROOT 后，安装第二版修复失效默认。卸载当前默认版本 1.26.5，真实目录与该默认文件消失。保留 1.26.2 和另放的同类路径。测试路径可命中 stock GVM 的模糊匹配，新版固定为完整发行名。
- 第二个正常窗口重开后仍发现 1.26.2，再次设置默认并由真实 shell 验证。
- 首轮隔离环境的 Git 读取超时。改为 Go 官方下载元数据，与 GVM 的 binary 安装方式匹配。缓存归档在读取线上列表期间仍可操作。有本机已有代理的复跑从正常窗口读取独立的 1.25.0 记录，夹具没有此归档或安装。
- 正式 AppContext 重跑三项 Go 回归通过。无代理直连请求超时的记录保留。线上读取与真实安装分别使用官方元数据和已校验的缓存归档。全新 GVM 安装器、现场归档下载、原版同数据截图、独立后审和 Linux 实机仍待验证。固定原版在 Windows 隐藏 GVM。

```sh
python3 tests/parity/verify-original-gvm.py --gvm GVM_1_0_22_ROOT
cargo test --locked --offline -p flyenv-application --test golang -- --include-ignored
python3 tests/ui/verify-go-gvm.py --gvm GVM_1_0_22_ROOT --verify-online --screenshots-dir OUTPUT
```

线上项使用本机已有的 HTTPS_PROXY 和回环 NO_PROXY。

[GVM 终端](go-gvm-terminal.png) · [实际默认版本](go-gvm-default.png) · [线上独立行](go-gvm-online.png) · [Go 官方发布](https://go.dev/dl/)
