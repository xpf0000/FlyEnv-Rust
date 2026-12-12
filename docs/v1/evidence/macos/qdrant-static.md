# Qdrant Static 与受管目录

[Q3、Q4 前审](../../reviews/qdrant-pre.md)。原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，本分支 `4b23bf682b00d01d38d306848295be7151cb2ddd`，两者起始干净。读原版 `src/fork/module/Qdrant/index.ts`、`3c11196e` 的安装及启动补资源修复、`043533fa` 的 `scripts/qdrant-test.ts` 与 Static 已安装标记回归，未执行旧版脚本。

- **REUSE**。仅 macOS Static。POST 查询 app=qdrant，非空列表按架构缓存一小时。按原版 URL 匹配 GitHub 正式发行文件，缓存 `qdrant/cache/qdrant-<版本>.tar.gz`。未加入包管理器或第三方构建。与 R-Nacos 共用 FlyEnv 目录、GitHub 摘要获取及下载限制，模块定义各自仓库、文件名、目标和停服行为。
- **ADAPT**。Transfer 持有版本、真实目录身份和租约，重复启动拒绝，切页继续、退出取消。校验 GitHub 标签、资产、摘要、可执行文件和真实版本，暂存中补齐独立 WebUI 资源，失败以告警保留主程序，取消时不发布。模块已装列表按受管 bin 和收据重验，外部同名版本不能授权删除。
- **ADAPT**。目标 `qdrant/packages/qdrant-<版本>/qdrant`。删除须先核实确认时的真实根、目录、bin 和收据，停服及移除前重验。目录含配置、数据、快照或未知内容时保留目录，在停服前拒绝并报告路径。仅在安装阶段成功补齐、身份未变的静态资源可随未初始化的程序删除。保留归档。
- `cargo test --locked -p flyenv-qdrant --test static_packages` 接入前因缺 Qdrant Static provider 如预期失败。

## 验证与保留项

本轮在 macOS 15.0.1 arm64、独立 Cargo 目标和临时数据根运行。未启用系统包管理器，未运行外部用户安装，未写原版仓库。原版针对安装目标运行 binXattrFix，原生解码器在私有暂存只写普通文件和目录，保留归档可执行位，不复制扩展属性。以程序实际执行 `--version` 成功且所报版本一致为准。

- `cargo test --locked -p flyenv-qdrant --test static_packages cancelling_a_bad -- --ignored --nocapture` 实测原版 API 返回 19 个 arm 版本。最高 1.20.3 匹配 `qdrant-aarch64-apple-darwin.tar.gz`，哈希来源显示 GitHub release asset digest。拒绝在途重复请求，损坏缓存重取，下载 6,855 字节后取消、退出，确认终态 Cancelled，目录、缓存、暂存无残留，revision 不递增，重开成功。
- `cargo test --locked -p flyenv-qdrant --test static_packages a_release_without -- --ignored` 通过。GitHub 1.2.2 的两个 Darwin 资产 digest 均为空。保留目录行，安装明确报告缺少 SHA-256，下载量为零，未信任预置的未校验文件。未逐项实测其余历史版本。
- `FLYENV_QDRANT_WEB_UI=<官方 ZIP> cargo test --locked -p flyenv-qdrant --lib genuine_dashboard_tree -- --ignored` 通过。实际 v0.2.13 的 dist 经发布、移动到移除暂存后身份一致。常规测试另覆盖新增文件、替换 index、软链、目录中已有配置和数据库、停服回调后新增文件、无数据确认移除。
- `cargo test --locked -p flyenv-core -p flyenv-rnacos -p flyenv-consul -p flyenv-etcd -p flyenv-qdrant` 常规 68 项通过、17 项默认忽略，其中 3 项本轮单独执行。R-Nacos 原有目录、发布摘要、过期与链接缓存、修改随包 .env 保护四项均通过。五个 crate 的 fmt 检查及 clippy 全目标拒绝告警通过。ohmyrust doctor 无阻断，部分可选工具缺失，分目录 audit 在 core/download、Qdrant 和 R-Nacos 均 100。迁移自测 7 项、架构自测通过。本分支 `python3 scripts/check-architecture.py` 唯一差异是主线另行接入的 Qdrant TSX 注册。
- Intel 仅发原版 API 的 x86 查询，未在实机安装。读取 GitHub 1.18.3 arm 资产 480429153，预期 27,178,392 字节，SHA256 `0cb040a261035c316779bd7b4cca2e6ab39faf62640d6918bbbe320e2a9a6547`。此分支未重复下载主线在取的整包。完整预置包与界面仍需主线复验。安装补 WebUI 的 `Publisher::prepare` 已预留接入位置，主线须接入 `web_ui::repair`，合并后以 `FLYENV_QDRANT_ARCHIVE=<qdrant-1.18.3.tar.gz> FLYENV_QDRANT_WEB_UI=<官方 ZIP> cargo test --locked -p flyenv-qdrant --test static_packages verified_tarball -- --ignored --nocapture` 核对缓存、执行、发现、移除和资源结果。未验证应用代理配置、跨页和 Finder。

## 主线集成复验

已在暂存发布前接入 web_ui::repair，启动时也调用同一逻辑。取回 1.18.3 官方 arm64 包，分段合并后长度和上列 SHA-256 均匹配。官方仪表盘 437336681 共 6,914,350 字节，SHA-256 为 `46bb39569f46dd578a8060e91ce972e4feb92f1b2439fc4e63b1909e055914b7`。运行上列 verified_tarball 测试，返回 Installed、GitHub release asset digest、无告警。实际执行、发现及删除通过。[普通窗口](qdrant-window.md)复验了同版外部程序、跨页、缓存及确认链。主线注册与架构检查通过。两份完整包均为预置缓存，客户端网络只验证目录、摘要和取消。
