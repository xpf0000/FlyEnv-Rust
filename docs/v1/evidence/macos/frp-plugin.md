# frpc 0.4.9、frps 0.3.1 · macOS arm64

2026-12-16。原版 c39c72d，[行为与历史](../../modules/frp-plugin.md)、[原版 76 图](original/frp-plugin/README.md)、[独立前审](../../reviews/frp-plugin-pre.md)、[独立后审](../../reviews/frp-plugin-post.md)。所有运行数据、配置及口令均为测试生成，未连接外部 FRP 服务或修改系统代理。

## 可复现命令

在仓库根配置开发手册中的 Rust 环境，使用空的临时目录。Cargo 的 offline 仅限制依赖解析。两个忽略用例顺序执行，第一条下载官方程序，第二条用此目录的两个二进制和相邻原版仓库已打包的插件。

```sh
cargo test --locked --offline -p flyenv-frp --lib
cargo clippy --locked --offline -p flyenv-frp --all-targets -- -D warnings
export FLYENV_TEST_FRP_ROOT="$(mktemp -d)"
export FLYENV_TEST_FRP_PLUGINS="$(cd ../FlyEnv && pwd)/dist/plugins-release"
cargo test --offline --locked -p flyenv-frp --lib -- --ignored --exact packages::tests::official_pair_shares_one_archive --nocapture
cargo test --offline --locked -p flyenv-application --lib -- --exact licensing::market_flow::approved_frp_package_and_host_lifecycle --ignored --nocapture
cargo test --locked --offline -p flyenv-core --lib files::
cargo test --locked --offline -p flyenv-application --lib plugins::
cargo test --locked --offline -p flyenv-kafka --lib
node --test tests/architecture/{frp,kafka,plugin-replacement}.cjs
python3 scripts/check-wire.py --write --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit
```

## 结果和边界

- 两次独立空目录均查到 34 个稳定版本。0.72.1 darwin_arm64 压缩包 13219871 字节，SHA-256 为 05b04f1b23ada78c1bd683f510914e4631e8726a3c069a2ab0327600b0aea6cc。两个任务同时提交，frps 下载全部，frpc 复用，分别校验归属、卸载、缓存重装。手动刷新绕过内存与磁盘版本表，进入页面沿用缓存。限流降级分支为离线回归。
- 真实 AppContext 用隔离许可和回环市场安装原版两个插件，执行外部布局的官方程序。随机测试端口。先占用服务端端口，确认预检拒绝后释放，实启，重复启动保持 PID，验证面板 HTTP 响应。指定编辑备用文件未改变当前配置，切换、加代理、拒绝重名、启动客户端，在两个进程之间回环双向传输。验证保存触发新 PID、过期代次拒绝、停服后不能用旧请求复活。三次回环均收到原样请求和应答。停用客户端后代理端口关闭且服务端 PID 不变。退出释放面板和服务端口。
- 首次只发 SIGINT 实测超时。macOS /bin/sh 启动的异步子进程可忽略中断，另用短时 sleep 独立复现。现在先按原版发 INT，1 秒后若仍在停止，复核私有进程组再发 TERM，合计等待上限仍为 10 秒。实际复测通过。配置模板仅转交正文匹配到的 FRP_ 前缀变量，含注释也可能匹配。没有透传整个桌面环境。日志按行过滤已知敏感项。
- 30 项模块测试，新增配置权限、8 MiB 上限、凭据、刷新及无收据目录。并行运行出现监听测试短暂占用，跳过归档子进程 12 次未再出现。仅对这两个测试互斥后全组连续 12 轮通过。文件相关 5 项、插件 61 项、Kafka 15 项、前端 26 项通过。桥接 64 个类型与 521 个方法通过，架构运行检查、反例、严格模块 Clippy 与 tsc 通过。没有运行无关模块的完整服务套件。
- 老版配置兼容范围限已授权目录下的文件格式。真实旧根迁移、未标记数据目录接管、真实证书面板、托盘与分组、非回环及不同架构未验证。NSH 文件选择器按证书和密钥扩展名过滤，未实现原版自动显示隐藏文件和所有文件过滤项，保留手动输入路径。

## 窗口与后审回归

```sh
python3 -B tests/ui/verify-frp-plugin.py --language en --screenshots-dir "$(mktemp -d)"
python3 -B tests/ui/verify-frp-plugin.py --language zh --screenshots-dir "$(mktemp -d)"
(cd docs/v1/evidence/macos/frp-plugin && shasum -a 256 -c SHA256SUMS)
```

[72 张 NSH 窗口](frp-plugin/)按语言和模块分别运行，英文浅色 1200×800、中文深色 900×800。每组客户端 26、服务端 10。另四个原版删除确认框由 macOS 原生对话框替代，app.onDialog 核对名称、取消和确认。仅使用临时 sleep 与失败夹具，启动期间文件锁触发代理与配置列表加载。表单阶段保留运行服务以测试变更落盘后应用失败。服务端用无实际端点的临时 TOML 延长读取时间以取证打开中状态，未打开外站。证书路径回填和选择按钮可用，未读取真实证书或私钥。

[视觉复核](../../reviews/frp-plugin-visual.md)发现全局错误提示被原生抽屉遮挡。改在抽屉内显示并允许关闭，TCPMUX 英文说明按需折行，重启失败明确显示已保存。复拍两语言的同状态窗口。运行时日志换链后，保留原 PID 和运行态并附加捕获错误，停服后确认目标未被写入。新增该项后模块 31 项通过，严格 Clippy 再通过。
