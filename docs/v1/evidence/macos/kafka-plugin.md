# Kafka 0.1.5 在 macOS arm64 的实测

2026-12-16。原版固定 c39c72d，见 [50 个原版状态](original/kafka-plugin/README.md) 和 [前置核差](../../reviews/kafka-plugin-pre.md)。下面从仓库根运行，用同一临时 KROOT 保留已校验的官方归档及解包结果。所有端口都先在回环随机分配。测试用临时插件市场、合成许可和独立 HOME，未写入个人 shell、Java 安装或系统 Kafka。

## 下载及启动

```sh
export FLYENV_TEST_KAFKA_ROOT="$(mktemp -d)"
export FLYENV_TEST_KAFKA_ARCHIVE="$(cd ../FlyEnv && pwd)/dist/plugins-release/kafka-0.1.5.flyenv-plugin"
export FLYENV_TEST_KAFKA_VERSION=4.4.0
cargo test --offline --locked -p flyenv-kafka --lib -- --ignored --exact packages::tests::official_install_and_cached_reinstall --nocapture
export FLYENV_TEST_KAFKA_BIN="$(cd "$FLYENV_TEST_KAFKA_ROOT" && pwd -P)/kafka/packages/4.4.0/bin/kafka-server-start.sh"
cargo test --offline --locked -p flyenv-application --lib -- --exact licensing::market_flow::approved_kafka_package_and_host_lifecycle --ignored --nocapture
```

- 本次未指定版本时最新即 4.4.0。Cargo 离线参数只控制依赖解析。Apache 下载和存档目录返回 10 个版本组，按官方 SHA-512 校验 Kafka 2.13 预编译包，135295923 字节，SHA-256 为 `5d46df16e8dbd228fed83c3e6fc4306916cf3d9156184a7fc2462e9ad9711a7d`。验证安装、按凭据删除、重建模块、重装传输 0 字节，退出 0，79.16 秒。
- AppContext 真实安装官方插件，未安装拒绝请求且不创建数据目录。选择上述隔离发行目录作为自选目录，验证 PATH、别名和 Java 自动选择 25。两端口与中文空格数据路径、配置默认值、过期保存拒绝、停止时快速报错、相同 PID 防重复启动、运行期拒绝修改绑定。主题初始为空，101 分区拒绝，2 分区创建、列举、停止、重启保留主题和原 KRaft 元数据、删除、再列为空、停用撤权且两端口释放。第一次 JVM 把含空格的日志路径拆成主类，退出 1。启动脚本改用发行目录的相对路径，日志目录按需映射为生命周期内的私有无空格别名。未修改官方脚本。修正后退出 0，22.84 秒。加入命令路径回归和身份检查后退出 0，22.73 秒。
- 受管版本发现补了私有目录软链调换用例。实测旧版 static-kafka-4.3.1 与 app/kafka/4.2.1 并存，JAR 路径与 CLI 回退，跨进程版本缓存，失效绑定与不完整扫描，测试结果见下。未把 x86_64、其他操作系统或主机已有 Kafka 算入。

## 受影响路径回归

```sh
cargo test --offline --locked -p flyenv-kafka --lib
cargo clippy --offline --locked -p flyenv-kafka --all-targets -- -D warnings
cargo test --offline --locked -p flyenv-application --lib plugins::
cargo test --offline --locked -p flyenv-application --test command_identity --test composer_alias
node --test tests/architecture/{plugin-replacement,kafka}.cjs
node ../FlyEnv/node_modules/typescript/bin/tsc --noEmit
python3 scripts/check-wire.py --write --self-test
python3 scripts/check-architecture.py --runtime
python3 scripts/check-architecture.py --self-test
python3 -B docs/v1/evidence/macos/original/kafka-plugin/verify.py
```

退出均为 0。Kafka 13 个常规测试，两个联网入口未由常规命令运行，真实下载安装入口如上单独执行。插件 61 个通过、1 个忽略。命令身份及 Composer 别名 3 个通过。Node 报告 9 项通过，含 8 项控制器断言及插件替换脚本。桥接匹配 64 个类型和 503 个方法。共享接口的验证范围按实际调用链选择。

## 原生窗口与异常退出

```sh
nsh check
python3 -B tests/ui/verify-kafka-plugin.py --fixtures-only --screenshots-dir "$FLYENV_TEST_KAFKA_ROOT/shots"
python3 -B tests/ui/verify-kafka-plugin.py --live-only --language en --screenshots-dir "$FLYENV_TEST_KAFKA_ROOT/shots"
python3 -B tests/ui/verify-kafka-plugin.py --live-only --language zh --screenshots-dir "$FLYENV_TEST_KAFKA_ROOT/shots"
(cd docs/v1/evidence/macos/kafka-plugin && shasum -a 256 -c SHA256SUMS)
```

- 使用上文临时目录和实际 Java 21，NSH 检查与双语窗口退出 0。[48 张实窗图](kafka-plugin)含英语浅色 1200×800 和中文深色 900×800。每种语言 4 张隔离夹具验证无版本、无 Java、隐藏 Java 页面跳转及版本列表。另 20 张使用校验后的 Kafka 4.4.0 副本。测试给 JDK 21 的私有启动器指定 IPv4 栈，使其能在仅放行 localhost 的沙盒内注册 broker。首次尝试出现 SocketException，只有 controller 监听，单改继承环境被监管器过滤，改由私有脚本直接传参后双端口归属相同 JVM。命令行检查指定 UTF-8 读取中文路径。
- 真实配置保存、日志回退、启动、人工选择 Java、双端口及实际 PID、主题新建校验、两个分区、删除取消与确认后重读、停服释放、连接失败均验证。日志回退使用测试数据，服务日志为真实内容。NSH 在 WindowServer 无图像时使用进程内绘制。相对原版差异和未实测项见[视觉审查](../../reviews/kafka-plugin-visual.md)。
- 观察异常退出时遗留的无效日志链接后，状态观察及早退失败均释放私有别名。新增自有子进程退出和同版多安装配置修订、日志优先级测试后 15 个常规测试通过，AppContext 再测退出 0，23.86 秒。调整 Java 禁选态颜色后首次重拍受未就绪的下一模块 Cargo 工作区影响中断，移出在建目录再拍 40 张运行状态通过。未认定为全部集成或发行验收。
