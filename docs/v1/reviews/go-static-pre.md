# Go 官方静态发行前审

固定原版 c39c72d 的 `GoLang/index.ts` 通过 `Base/index.ts::_fetchOnlineVersion` 取得当前平台行。各行保留实际安装目录、下载路径和平台二进制，Unix 解开 tar.gz 后清平一级 `go` 根，Windows 解开 ZIP 后对应 `bin/go.exe`。版本库的删除与已安装列表刷新共享该行状态。真正的项目运行依赖同包的 `bin/gofmt`、标准库和编译工具，不能用空二进制或只运行版本字符串作为安装验收。

`be278459` 的隔离 GOROOT 同样适用于新解包的版本检查。两份原版已经校验的缓存归档在 [GVM 原版回归](go-projects-pre.md) 完成实际安装。1.26.5 的 macOS arm64 官方归档有 16,693 个条目，无符号链接或硬链接。按根路径限制解包并保留必要的执行位后实际执行了 `go version` 和 `go tool compile -V`。现有 TarXz 和 ZIP 限制由原测试继续覆盖。

原版目录来自版本聚合服务，Rust 使用 Go 官方平台元数据及同一发行的摘要，校验整个包后原子发布自有目录。Go 官方下载入口一次 HTTPS 重定向到 Google 的发行目录。实际网络验证表明直接访问同一官方目录可完成下载。下载给 AppContext 的受管传输，取消或失败在发布前回收暂存，卸载只接受本模块发行收据。[Go 官方归档与 SHA256](https://go.dev/dl/)
