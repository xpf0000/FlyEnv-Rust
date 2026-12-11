# 离线许可证与两个新增入口后审

审查者 visual，macOS arm64，原版 c39c72d，原生 4eaa4eb 加本次最终所有者释放修订。复核了 195ea6a 首稿、4165380 的目录和验码修订及其重放到主线后的最终版本。局部离线资格、Cron 与启动组新增可合并。[独立前审](license-offline-independent-pre.md)与[首稿问题](license-offline-draft.md)。

| 核对项 | 复验结果 |
| --- | --- |
| 发行方与机器绑定 | 从固定原版 license.ts 独立重组公钥，294 字节 DER 与原生内置发行公钥逐字一致。原版共享函数在一次性密钥和模拟身份下接受同机，拒绝错机、损坏、无凭据及身份不可得。原生在合法公钥恢复之前不会读取设备身份，恢复的内容必须匹配本地摘要，真实发行公钥拒绝测试签名。 |
| 保存及重开 | 前一版保留输入原文。用同一测试签名和旧解析可忽略的空白，1844 字节输入仍恢复原有测试身份，却产生 9355 字节 JSON，超过读取上限 8192。修订后写入标准 base64，单链接普通记录为 0600。实际读取、无效候选之后保留、重开和两个业务消费者均通过。 |
| 私有目录 | 使用持有的目录描述符读取和暂存，校验当前目录和 instance.lock 的设备与 inode，读前后比对目标。初始化标记通过目录描述符发布。提交前复核暂存文件和先前记录的身份。真文件换目录、还原、替换锁和记录软链均重新验证。 |
| 新增边界 | 首个任务、首个组和两者的读取均不依赖已激活。二次新增由同一资格所有者判断。独立 AppContext 回归在临时 license 目录置入无主文件，两项首建均成功，两个第二次新增均返回原始 ownership，两份清单和无主文件原样保留。[回归](../../../crates/application/tests/license_storage_failure.rs) |
| 设置页 | 用实际 License.tsx 回调和模拟桥依次验证，初始已激活，提交无效候选仍保留已核实资格，显式刷新失败显示未知并报告读取错误，重试恢复，离开后忽略迟到读结果。输入采取遮盖并在提交后清空。本次只检验状态逻辑。 |

独立复跑曾在最后一个所有者释放后立即重开得到 `inUse`。4eaa4eb 的并行套件另外运行 100 次又出现一次。保留 `File::try_clone` 后确定性复现。修订沿用 Sites 的最终所有者规则，释放私有 Storage 时由唯一 Arc 所有者显式解除文件锁，另一个真正持有 Arc 的所有者仍保持独占。

修订后每轮默认并行执行 7 项许可证测试，连续 100 轮通过。独立的双消费者存储故障集成测试 1/1，协议校验 39 个 DTO/枚举及 63 个模块方法，Clippy 和格式检查通过。

独立命令在同一冻结树执行，原版脚本使用 Node 22.23.3。运行仅用临时数据。未取本机身份、真实许可、账户或网络服务，也未启动原生窗口。

```sh
node tests/parity/verify-original-license.mjs /path/to/FlyEnv
cargo test --locked -p flyenv-application --lib licensing::
cargo test --locked -p flyenv-application --test license_storage_failure
python3 scripts/check-wire.py --self-test
```

Electron 旧许可的授权导入、账号网络操作、Windows 存储及机器身份回退、Linux 与 Windows 实机、其他消费方和真实发行凭据仍需各自验收。
