# Zig 前审

runtime_first 在未看主清单时检查 c39c72d 原版入口、历史、已删断言和双语实拍，随后交叉复核 [ZIG1–5](../modules/zig.md)。通过，保留开发版后缀、MacPorts 精确名称和公共版本缓存失败隔离。原版 MCP 的 queryable 与 installable 列表均包含 Zig，生命周期列表排除工具链。

2026-12-13 macOS arm64 实发只读目录请求，两条 FlyEnv 记录与官方 aarch64-macos.tarball 逐字相同。master.version 为 0.18.0-dev.1708+99ab0934a，54,874,636 字节。稳定版 0.17.1，54,001,240 字节。shasum 均为 64 位十六进制，size 为字符串。官方索引只校验已有行，正式版可按键取版本，不能扩展原版目录。一行不符不能让另一行失效。此处尚未验证下载内容。
