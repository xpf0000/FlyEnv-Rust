# MinIO macOS arm64 增量验收

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，新仓起点 c17d4618，macOS 15.0.1 arm64，Rust 1.100.1。仅本模块，未做发行验收。构建使用 `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"`。旧版 507a0a34 [私有服务](minio-service.md) 保留双发行分库、遮盖、旧游标冲突等历史观测。版本发现、服务参数、配置和目录有改动，不能单靠旧窗口关闭对应行为。

## 来源

- brew.real PASSED（OS 独立命令）。用户明确许可仅安装卸载 minio。实读 `brew info --json=v2 minio`，stable 2025-10-15T17-29-55Z，deprecated，未禁用。原先未安装，dry-run 只有一项。关闭自动更新、清理、依赖检查和自动移除，执行 `brew install --force-bottle --formula homebrew/core/minio`，/opt/homebrew/bin/minio 指向 ../Cellar/minio/2025-10-15T17-29-55Z/bin/minio，临时 HOME 下 --version 返回 RELEASE.2025-10-15T17-29-55Z (9e49d5e7)，随后 `brew uninstall --formula homebrew/core/minio`。前后 brew list --versions 一致，临时新建空 etc/minio 已用 rmdir 清理。未动既有 var/minio、服务、信任和 PATH。这不是应用 PTY 证据。
- [静态目录、真实发布与缓存](minio-sources.md)。[原版渲染和度量](original/minio/README.md)。[配置字段](minio-form.md)。

## 检查和复测条件

- 初次 ohmyrust audit --cwd crates/modules/minio --json 报告两个历史 expect。改为传播错误和条件匹配后退出 0。
- ConfigScrollbar 首次实窗触发开发宿主重建，attach 64666 无会话，退出 1，不能当作滚动条断言结果。
