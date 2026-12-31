# Linux arm64 原版 Consul 和 R-Nacos 数据重开

2026-12-31。原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，Rust 起点 `5bf84a767aa4e9e3c41f5f6b7d015cc54020235f` 加已有服务治理改动。[独立前审](../../reviews/governance-existing-pre.md)已核对原版共享路径、服务启动顺序、健康语义和数据边界。[macOS 窗口与反例](../macos/service-governance/existing.md)另验配置和进程登记。

## 准备和运行

macOS arm64 上使用 vfkit、Debian 13 arm64、`6.12.117+deb13-cloud-arm64`。按[通用来宾](../../../../tests/parity/verify-governance-linux.py)的 PACKAGES 准备 arm64 或 all 软件包，存为 `$DEBS/<包名>.deb`，内核 deb 单独传入。来宾仅有回环，未挂载宿主目录。一次性内存文件系统以 UID 1000 建立 `/home/fly/.config/FlyEnv`。旧程序可能监听通配地址，0.7.10 的真实启动放在这个隔离环境里执行。

使用目标平台的 GNU 链接器及 OpenSSL 开发文件。保留编译结果中两个 integration test 的原文件内容，分别复制到 `$BIN/existing_consul_linux` 和 `$BIN/existing_rnacos_linux`，下列脚本按 Cargo 消息里的目标名选取。

```sh
cargo test --offline --locked --target aarch64-unknown-linux-gnu -p flyenv-consul -p flyenv-rnacos --lib --test existing_consul_linux --test existing_rnacos_linux --no-run --message-format=json > "$BIN/build.jsonl"
python3 -B - "$BIN" <<'PY'
from pathlib import Path
import json, shutil, sys
dest = Path(sys.argv[1])
for row in (dest/'build.jsonl').read_text().splitlines():
    obj = json.loads(row)
    if obj.get('executable') and obj['target']['name'] in ('existing_consul_linux','existing_rnacos_linux'):
        shutil.copyfile(obj['executable'], dest / obj['target']['name'])
PY
python3 -B tests/parity/verify-governance-existing-linux.py --vfkit "$VFKIT" --packages "$DEBS" --kernel-deb "$KERNEL" --binaries "$BIN" --dist "$DIST"
```

[来宾脚本](../../../../tests/parity/verify-governance-existing-linux.py)校验以下本地样本的 SHA-256，再从归档中提取对应程序。校验值用于复现本次测试。

| `$DIST` 中的文件 | 上游发行 | SHA-256 |
| --- | --- | --- |
| rnacos-0.7.10.tgz | [0.7.10](https://github.com/nacos-group/r-nacos/releases/tag/v0.7.10) | `7f90efcd816410b4fb37fc36a62affc08918ba250c06eed04ada8d4ec75c910c` |
| rnacos-0.8.6.tgz | [0.8.6](https://github.com/nacos-group/r-nacos/releases/tag/v0.8.6) | `4a89d20084bf8671781c0f50b7941144005382a9b73e8a05159005b84640db71` |
| consul-2.0.3.zip | [2.0.3](https://releases.hashicorp.com/consul/2.0.3/) | `7551d8f07cbfb633d260fe27a9f7144ce08f1cb964e31e15788309dfb6c2fda5` |

## 实测

首次试验 0.7.10 已输出 `rnacos started`，对新版本 readiness URL 的请求持续返回 404。随后按旧端点建立样本并写入业务值，旧的 Rust 就绪检查仍在 30 秒后超时。对照 [0.7.10 路由](https://github.com/nacos-group/r-nacos/blob/v0.7.10/src/web_config.rs)、[健康处理](https://github.com/nacos-group/r-nacos/blob/v0.7.10/src/openapi/health.rs)和 [0.8.6 对应入口](https://github.com/nacos-group/r-nacos/blob/v0.8.6/src/web_config.rs)，只为 0.7.10 选择 `GET /health`，验证 HTTP 200 及 `success`。其他版本继续用 readiness 和 `OK`。一次轮询只发一次请求，仍验证监听进程。

每轮先在来宾中用原程序按原目录、参数及启动日志写入值 `retained`，发送 INT 并等待退出。随后在新的测试进程里从模块入口重开。每次确认 Running，回读业务值，停止后确认 Stopped，比较原配置、文件身份和宿主登记，旧数据目录中没有新增发布标记。

- [R-Nacos](../../../../crates/modules/rnacos/tests/existing_rnacos_linux.rs) 从 0.7.10 重开，切至 0.8.6 再重开 0.8.6，三轮保留原目录、index、log_1 和业务值。
- [Consul](../../../../crates/modules/consul/tests/existing_consul_linux.rs) 的 2.0.3 两轮验证 0777 目录兼容、节点 ID、Raft 元数据库与 KV。

修复及最后的日志校验增补后都重建并通过，来宾输出五次 `retained original data and configuration`，最终 `GOVERNANCE_GUEST_DONE rc=0`。本项覆盖 Linux 服务实进程和文件，不计为本次 GTK 窗口复测。Windows GNU x86_64 此次只通过两个模块的 `cargo check --offline --locked --target x86_64-pc-windows-gnu --all-targets`，实际运行仍待验证。
