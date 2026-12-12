# Windows x64 与 arm64 Rust 交叉预检

2026-12-12，从 macOS 15.0.1 arm64 使用 Rust 1.100.1 和当前工作区运行。产品源码对应 `5ebbbed`，同时带有在 Unix 工作流测试内增加五分钟检查的修改。锁文件保持不变。

| 目标 | 锁定工作区所有目标检查 | 工作流测试链接 | 执行 |
| --- | --- | --- | --- |
| `x86_64-pc-windows-gnullvm` | 退出 0 | 退出 0，PE32+ x86-64 console | NOT_RUN |
| `aarch64-pc-windows-gnullvm` | 退出 0 | 退出 0，PE32+ Aarch64 console | NOT_RUN |
| `x86_64-pc-windows-msvc` | 退出 101，`lzma-sys` 构建 C 代码缺少 SDK 的 `stdlib.h` | NOT_RUN | NOT_RUN |
| `aarch64-pc-windows-msvc` | 退出 101，同一缺失的 Windows SDK 头文件 | NOT_RUN | NOT_RUN |

GNU LLVM 走项目已锁定的原生依赖，保留平台分支及 Cargo 的测试目标。用 `file` 检查工作流测试程序机器类型。工作区检查报告了 Windows cfg 下的未用导入、未用依赖和死代码警告。实际 Windows 应用的 NSH runner、MSVC 发行、窗口、服务和系统 API 工作流仍待对应环境验收。同时运行两个服务和两个 PTY 的用例只在 Unix 上编译和执行。

GNU LLVM 目标使用固定的 [LLVM-MinGW 20261117](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261117) macOS universal UCRT，归档 SHA-256 `98d340bbb8d46b09ad6886ffba88bd9d5415e131c316de48e6bd7647377446aa`。Rust 目标标准库按本机固定的 Rust 分发清单验证。x64 为 `3bb7db0c0ccd10dd6f4c4f15929d0a0f7552e6972a3957121c3252d69369d3d7`，arm64 为 `5cf0d379646dcbf7bcb21339d93dd97eaad81e7a442120b4b5ce627b52488a83`。两种 MSVC 标准库也完成归档校验，x64 为 `d0c5ef973943cc926f5d57716ffbaec82f94f30557da4607a668ba9b09b922a6`，arm64 为 `4990d34020bda10de25057b13af118df48139af599d10e62621e0b865af4793b`。标准库与交叉工具链均位于临时目录，没有变更当前 rustup 工具链的已装目标。

对每个 GNU LLVM 目标，把对应的标准库解包目录链接到临时 `sysroot/lib/rustlib/TARGET`。通过 `RUSTFLAGS="--sysroot PATH_TO_TEMP_SYSROOT"` 使用该目录。设置目标的 `CC` 为 LLVM-MinGW 的 `ARCH-w64-mingw32-clang`，`AR` 为同目录的 `llvm-ar`，并将 Cargo 目标专用的 `LINKER` 设为同一个 Clang。两个目标分开运行并使用同一个临时 Cargo 输出路径。

```sh
cargo check --workspace --all-targets --locked --target "$target"
cargo test -p flyenv-application --test workflow --no-run --locked --target "$target"
```

MSVC 初次试验只替换临时 Rust sysroot，使用本机已有 C 编译器，失败点在依赖的 C 编译。两轮交叉工具、目标程序及缓存均已清理。
