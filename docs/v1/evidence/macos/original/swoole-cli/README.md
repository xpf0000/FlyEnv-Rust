# Swoole CLI 原版与官方预编译包

从仓库根执行 `node docs/v1/evidence/macos/original/swoole-cli/original-assertions.cjs ../FlyEnv`。固定版本的 [14 个断言](original-assertions.txt) 覆盖六个预设、路径、推断与版本解析。

按 [官方资产记录](macos-asset-metadata.tsv) 下载两份 macOS arm64 归档，核对 SHA256 后用 tar 单独解出 swoole-cli，在隔离 HOME 下运行 --ri swoole 和 -v。

- 6.2.5 的 SHA256 与 GitHub 一致，Mach-O arm64，LC_BUILD_VERSION 最低 12.0。macOS 15.0.1 上两次命令均因系统 libSystem 缺少 _strchrnul 而由 dyld 终止。实际安装验收须保留该失败。
- 5.1.8 的 SHA256 与 GitHub 一致。--ri swoole 退出 0，包含 Swoole => enabled 和 Version => 5.1.8。-v 退出 0，输出 Swoole 5.1.8 (cli)。以上为直接调用官方二进制的证据，应用安装和项目启动另验。
