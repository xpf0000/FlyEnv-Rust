# macOS R-Nacos Static

对应 [R7 前审](../../reviews/rnacos-pre.md)。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c` 和新工作树 `5261f14f1020782de424e4fe8ed4618788b4d36e` 起始均干净。已读 `src/fork/module/Rnacos/index.ts` 的原版 `_fetchOnlineVersion('r-nacos')`、`416f6c7b` 的 binXattrFix 与 `src/fork/Fn.ts`。已读 `043533fa` 的版本安装标记测试，原版测试未在本次运行。

- **REUSE**。原版的 macOS POST 目录、非空一小时缓存、目录行版本与下载 URL。模块持有 Transfer，重复请求互斥，跨页继续，取消或应用退出后回收。安装使用原版对应的 macOS 预编译包，包名 `rnacos-<版本>.tgz`，不涉及软件构建。
- **ADAPT**。转用受管安装目录 `rnacos/packages/rnacos-<版本>/rnacos`，归档位于 `rnacos/cache`。发布前比对 GitHub 标签、资产名、URL、SHA256、实际版本。损坏缓存重取，仅在成功时提交。保留原有安装收据和身份复核，陌生文件拒绝删除。共享 tar 解码器只写普通文件及目录，不继承归档扩展属性。原版针对安装目标的 binXattrFix 在新解码路径下以本次解出的受管程序能正常运行作为验证，不更改外部程序。

## 实测与限制

在 macOS 15.0.1 arm64 使用临时 Cargo 调用方、临时模块根和独立 target，直接引用本分支的 `releases.rs`、core 及服务分支 `880b69f` 的 `discovery::probe` 和 `discovery::parse`。服务端注册、运行服务、界面、系统包管理器与特权操作均不在此轮测试范围。临时调用方不入库。

1. `POST https://api.one-env.com/api/version/fetch` 的 `{"app":"r-nacos","os":"mac","arch":"arm"}` 返回 0.8.9、0.7.10、0.6.22、0.5.23，x86 请求成功但列表为空。未在 Intel 实机安装。独立读取 `https://api.github.com/repos/nacos-group/r-nacos/releases/tags/v<版本>`，前三行存在匹配的 darwin arm64 digest。0.5.23 的 digest 为 null，未发布校验清单。保留其目录行。临时调用方实测此版本安装返回缺少 SHA-256，下载量为 0，未提交任何程序。
2. 0.8.9 对应 GitHub asset 808862654，归档 14,718,571 字节。官方源单请求缓慢，验证用归档由已有官方请求的前 3,706,821 字节与同一 GitHub asset 的后续范围请求组成，`LC_ALL=C shasum -a 256` 核对为 `f4eb03958aaf162937d64371094959a51bb565466d5248b54c8197dc6318fcf9`。产品路径未加入分段请求。真实 provider 单独验证坏缓存删除与重新下载，在收到 1,371 字节后取消，终态 Cancelled，未留缓存、安装目录或暂存。未完成产品内部整包网络传输。
3. 以原名 `rnacos-0.8.9.tgz` 预置完整包，`Packages::<Publisher>::catalog`、`install` 和 `transfer.snapshot` 实测使用在线 GitHub release asset digest，归档下载量为 0，校验、解压与受管程序 `--version` 成功。初测删除因归档中另有原装 `.env` 而被拒绝。增加可选配置指纹后复测，`owned_bin` 与目录身份通过，额外未知文件拒删，原装环境文件未变时可移除，归档保留。独立重装改写 `.env`，刷新前后都阻止删除并保留用户内容。ZIP 模块默认没有此配置字段，保留既有缓存文件名、SHA256SUMS 来源及删除策略。
4. 临时 crate 的 `cargo +stable test --offline --lib` 通过目录、摘要、过期及异常缓存、修改随包配置后阻止停服四个回归，`cargo +stable clippy --offline --tests -- -D warnings` 通过。Cargo 的 offline 只约束依赖解析，provider 实测正常联网。共享层改动单独运行 `cargo test --locked -p flyenv-core -p flyenv-etcd -p flyenv-consul`，51 项通过，9 项默认忽略。相同三 crate 的 `cargo clippy --locked --all-targets -- -D warnings` 通过。分目录 ohmyrust audit 在 core/download 和 rnacos 上均为 100，doctor 无阻断但可选组件缺失。迁移自测 7 项、架构自测和共享层架构检查通过。
5. 本提交基线没有 R-Nacos 的 Cargo.toml，仅按分工提交 provider 和公共下载层。共享层检查时暂时移出未组装的模块源码，模块由临时 crate 单独检查。并入完整模块后需再跑 `cargo test --locked -p flyenv-rnacos`、架构检查、真实应用流程及独立后审。目录缓存限一小时、分架构，发布方摘要只在进程内按完整 URL 保留一小时，跨进程重新安装仍需网络核验。代理设置沿用公共 HTTP 逻辑，未单独核实。
