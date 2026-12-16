# CLIProxyAPI · macOS arm64

对照[原版 22 帧](original/cliproxyapi/README.md)与[23 帧原生窗口](cliproxyapi/sha256.txt)。实测用临时应用目录与 HOME、独立 auth-dir、127.0.0.1 随机端口，关闭管理面板下载，不连接账号或调用模型。

```sh
cargo test --offline --locked -p flyenv-cliproxyapi --lib -- --include-ignored
cargo clippy --offline --locked -p flyenv-cliproxyapi --tests --no-deps -- -D warnings
base="$(mktemp -d)"
curl -qfsSL https://github.com/router-for-me/CLIProxyAPI/releases/download/v7.2.113/CLIProxyAPI_7.2.113_darwin_aarch64.tar.gz -o "$base/official.tgz"
python3 -B tests/ui/verify-cliproxyapi.py --archive "$base/official.tgz" --screenshots-dir "$base/shots"
```

- 9 项 Rust 测试通过。空目录的联网用例从原版 one-env 接口获取 8.1.28 和 8.0.80。实际下载发布第一个版本，SHA-256 为 e49c57565287d3a3c0df80245a75157a84d79dc727e081b0d13468fb75b18a44，检查官方元数据、受管安装状态、可执行文件与收据，按身份卸载成功。两个归档均独立核对过五个根文件。
- 双语窗口另以固定 7.2.113 的预置版本列表和归档验证缓存安装。摘要见[包审查](../../reviews/cliproxyapi-static-pre.md)。英文 1200 浅色和中文 900 深色，验证空态、版本来源、双语默认与环境文件、服务行、管理按钮、双日志与卸载。初轮目录错位已修复。最终运行 PID 34512、34697，端口 54994，分别检查进程参数、仅回环监听、3 秒后 HTTP 200、无新增启动脚本、停服或运行中卸载后回收，保留配置和用户目录。中文卸载后重开验证缺版本自动定位。
- Clippy、TypeScript、架构自测和运行时检查通过。桥接检查通过 63 个 DTO 或枚举与 446 种模块方法，含 webUrl 的合法和多余参数检查。
- 未执行实际 Homebrew 安装或卸载、远程存储或管理登录、托盘和 MCP 消费端联调。未打开真实代理管理页，链接逻辑由端口测试和原版外链记录覆盖。
