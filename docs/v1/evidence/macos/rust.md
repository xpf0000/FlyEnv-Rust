# macOS Rust 项目、预编译工具链与 Rustup

原版固定 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。本轮实际平台为 macOS arm64。
[原版 Vue 窗口](original/rust-pages/README.md) · [迁移条目](../../modules/rust.md)

```sh
python3 -B tests/ui/verify-rust-projects.py --rustc "$RUSTC_A" "$RUSTC_B" --screenshots-dir "$OUTPUT"
python3 -B tests/ui/verify-rustup.py --screenshots-dir "$OUTPUT"
cargo test --locked -p flyenv-interpreters --test rust_discovery
cargo test --locked -p flyenv-interpreters --test rust_release -- --ignored --nocapture
FLYENV_TEST_RUST_ARCHIVE="$ARCHIVE" cargo test --locked -p flyenv-interpreters --test rust_release -- --ignored --nocapture
```

- 正常窗口实际运行 1.100.1 和 1.81.0 两套 rustc，各有独立工作目录和环境。最终实跑中 `rust-0` 重启到 PID 21886，兄弟项目保持 PID 21813。应用退出后两个进程与启动文件均回收。中文重开先在展开的侧栏启动已登记项目，随后停止并缩到 900×800。早期用例先缩窗，侧栏收起后等待不存在的开关。RustRover 实测到菜单项，已安装的 IDE 启动仍待验。[运行](rust/en-rust-running.png) · [日志](rust/en-rust-log.png) · [中文菜单](rust/zh-rust-menu.png)
- [七列项目](rust/en-rust-list.png)、[六列服务](rust/zh-rust-service.png)、[Static](rust/zh-rust-static.png)、[单公式 Homebrew](rust/zh-rust-homebrew.png)及 [私有别名](rust/en-rust-alias.png)走正常入口。对照经过两个实窗，原版相同尺寸和主题保留在 `original/rust-pages`。Homebrew 使用只读的公式查询夹具。
- 版本发现覆盖自定义目录、独立的 Cargo 与 Rustup 根、旧安装目录、失效文件以及缓存命中。与真实编译器同名的 Rustup 代理不计入。项目进程只调用 `rustc --version` 验证选定的运行时。
- 在线下载实际收到 Rust 1.100.1 arm64 的 156,751,084 字节。SHA-256 为 `d3ef86b9c27587497485824d8d485146c6759041c6f343e81f962213b3ea6752`。耗时 79.96 秒，包含安装后发现、重开、伪造删除凭据拒绝和真实卸载。缓存测试以同一官方摘要重核，归档下载量为 0 字节。
- 官方 1.100.1 发布件含 67,784 个目录或文件。官方 128 MiB 的 XZ 字典解码需要约 129 MiB。通用 128 MiB 限制首次准确拒绝，Rust 专用限制调整到 132 MiB 后通过，仍对条目、展开大小和路径单独限流。官方 `install.sh` 仅落位预编译产物至私有 staging。
- 1.100.1 缓存复测 81.10 秒。移除 `bin/cargo` 后 `installed=false`，受管身份和有效删除凭据仍可用。1.48.0 官方 Intel 归档实际 119,510,748 字节，SHA-256 为 `33dabae51fbe01061c6ef0bffddc585a34516543e51ffff1e09e80b6245cee1b`。Apple Silicon 上单独实测冷 Rosetta 运行 `rustc --version` 为 11.064 秒，随后同一路径 0.030 秒。只增加受管旧版的首次验证和正常发现时限。实包终次 47.93 秒，安装、正常发现、重开、已装状态重查、拒伪造凭据和卸载通过。Rust 1.49 起才有官方 macOS arm64 预编译包。[Rust 1.49 发行说明](https://blog.rust-lang.org/2020/12/31/Rust-1.49.0/)
- Rustup 在真实 AppKit 用私有安装夹具从 `/dev/tty` 接收 Return，验证首装、完成即重探、版本失败后重试、跨标签重新挂接和取消回收。数字卸载只删除对应主机的数字工具链，保留同版 stable 与异构工具链。默认切到 1.84.0 后重开成功，目标安装和删除按已列出的工具链 ID 执行。[未装](rust/en-rustup-missing.png) · [引导终态](rust/en-rustup-bootstrap.png) · [运行终端](rust/en-rustup-running.png)
- 版本、目标的搜索输入前后含空格，均按筛选结果断言可见行及隐藏行，再用键盘清除恢复。中文深色实窗保留工具链和目标状态。两语共同卡头和表位置复核见独立后审。[版本搜索](rust/en-rustup-version-search.png) · [目标搜索](rust/en-rustup-target-search.png) · [中文版本](rust/zh-rustup-versions.png) · [中文目标](rust/zh-rustup-targets.png)

锁定的 Rust 模块、Rust 项目、严格定向 Clippy、NSH、协议和架构负向夹具均通过。实际公共回归验证 Nginx HTTP 200、Redis RESP PONG、独立停止及重开偏好。`ohmyrust audit --strict` 仍报告现有 94 错误和 69 警告，Rust 本轮触发的一项生产 panic 宏已改为类型化错误。

系统包管理器写操作、未授权的真实 Rustup 变更、MCP、托盘、旧用户数据和 Intel 机器待验。项目 sudo 与外部 PID 是共用项目工作包的剩余行为。
