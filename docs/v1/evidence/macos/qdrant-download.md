# Qdrant Q3 · 空缓存安装与失败恢复

2026-12-22，macOS 15.0.1 arm64。固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c，[前审 Q3](../../reviews/qdrant-pre.md)。沿用[上轮 Static](qdrant-static.md) 的取消、无发行摘要及命中缓存断言。因其仅验证下载前缀与预置归档，本次单独测试生产 QdrantModule → VersionProvider → managed_zip、github_release、web_ui。两项均属 `qdrant.sources`，证据等级为真实 macOS 网络与文件系统，未操作 UI、应用代理或系统包管理器。

生产路径基于 a95ca47a7f3d5bf465010d134373cee2cc6ee91d，新增[测试](../../../../crates/modules/qdrant/tests/static_packages.rs) Git blob 3f5f0b1c1b82f021774d246104cabc199934a2a0。测试产物 static_packages-29eb8ee9eeb7bd61 SHA-256 为 0b787d1dfc6a3cb7094c8bf8f10258126e3b3eb6317d296a1b301e7beea5f026。后续库登记操作独立于此处安装路径。

- **qdrant.sources.download-retry · PASSED**。临时根实时取目录，1.18.3 本机未安装。归档路径放置指向缓存目录外的临时文件的软链，GitHub 摘要取得后返回 Error，错误指向 qdrant-1.18.3.tar.gz，下载 0 字节。链接及目标文件内容保持不变，未发布目录，安装列表仍未安装，revision 0。
- **qdrant.sources.download-live · PASSED**。只移除测试软链，确认 tar.gz 与 Web ZIP 均不存在，原实例再次安装同版。Installed，27,178,392 / 27,178,392 字节，100%，无告警。归档与 GitHub release asset digest 均为 `0cb040a261035c316779bd7b4cca2e6ab39faf62640d6918bbbe320e2a9a6547`，v0.2.13 ZIP 摘要为 `46bb39569f46dd578a8060e91ce972e4feb92f1b2439fc4e63b1909e055914b7`。检查真实程序与 static/index.html、目录已安装标志及 revision 1。测试根由 TempDir 回收。

首次编译预检命中旧 rustc 1.86，依赖拒绝编译。按 README 在当前 shell 前置 rustup（rustc 1.100.1）后运行以下命令，退出码均为 0，实测 1 passed，4 filtered out，17.00 秒。

```sh
export PATH="$HOME/.cargo/bin:$PATH"
cargo test --locked -p flyenv-qdrant --test static_packages cold_download -- --ignored --nocapture
cargo clippy --locked -p flyenv-qdrant --test static_packages -- -D warnings
rustfmt --edition 2024 --check crates/modules/qdrant/tests/static_packages.rs
```
