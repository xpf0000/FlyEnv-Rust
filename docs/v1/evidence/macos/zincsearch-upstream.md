# ZincSearch 官方 macOS 预编译与回环运行证据

2026-12-14 在 macOS arm64 验证上游 v0.4.10 与 v1.0.0-beta3。证据来自官方 HTTPS 归档和直接启动的官方 Mach-O 程序。FlyEnv-Rust 集成窗口、macOS Intel 实机、跨版本复用同一数据库和回滚不在本次实际验证内。

两份归档按文件验证 SHA-256，分别与官方 checksums.txt 和 GitHub 资产 digest 一致。归档中可用可执行件均为 arm64 Mach-O，提取时要求普通文件。只在私有临时目录读写并在试验完成后回收。两个版本 LICENSE 均为 Apache-2.0。 [v0.4.10 资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v0.4.10) [v0.4.10 校验清单](https://github.com/zincsearch/zincsearch/releases/download/v0.4.10/checksums.txt) [v1.0.0-beta3 资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v1.0.0-beta3) [v0.4.10 许可](https://github.com/zincsearch/zincsearch/blob/v0.4.10/LICENSE) [v1.0.0-beta3 许可](https://github.com/zincsearch/zincsearch/blob/v1.0.0-beta3/LICENSE)

| 检查项 | v0.4.10 | v1.0.0-beta3 |
| --- | --- | --- |
| 私有探测 cwd/data，无首启认证 | version 运行失败 | version 运行失败 |
| 私有探测 cwd/data，传一次性首启认证 | 实际输出 0.4.10，创建 probe data | 实际输出 1.0.0-beta3，创建 probe data |
| 真正拥有 127.0.0.1 监听的进程 | 首启、重启均确认 PID | 首启、重启均确认 PID |
| GET /healthz 和根页面 | 200，根返回 302 并跳到 ./ui/，GET /ui/ 为 HTML 200 | 同左 |
| GET /api/index，无认证 / 错误认证 / 有效认证 | 401 / 401 / 200 | 401 / 401 / 200 |
| POST /api/flyenv-macos-proof/_doc 与检索 | 写入 200，刷新后按标记检索到 1 条源字段匹配的文档 | 同左 |
| 不再传引导认证、保留同一数据目录后重启 | 有效认证仍为 200，错误和缺认证仍为 401，检索到同一 ID | 同左 |
| SIGTERM 回收 | 首启、重启进程均退出为 0，回环端口关闭 | 同左 |
| stdout/stderr 文件 | 首启 101 / 23 行，重启 101 / 14 行 | 首启 103 / 22 行，重启 103 / 13 行 |

两个版本均在 stderr 记录正常的 Server shutdown ok，stderr 有错误和普通诊断，不能仅凭 stderr 非空判断启动失败。两个官方程序均在全新 data 上需要首启管理员凭据，连 version 分支也受到 Go 初始化影响。已存在的 data 重开可省略引导变量，存储的认证状态不变。探针使用进程内随机测试凭据，没有把值写入命令行、该记录或保留源码。读取两个流时额外断言不含测试凭据。 [v0.4.10 路由](https://github.com/zincsearch/zincsearch/blob/v0.4.10/pkg/routes/routes.go) [v1.0.0-beta3 路由](https://github.com/zincsearch/zincsearch/blob/v1.0.0-beta3/pkg/routes/routes.go) [官方首次认证说明](https://zincsearch-docs.zinc.dev/quickstart/)

复查使用本页所列确切归档和摘要。用独立数据目录和私有工作目录，绑定 127.0.0.1 的空闲端口，单独保存 stdout/stderr。测试进程环境显式关闭 ZINC_TELEMETRY、ZINC_SENTRY、ZINC_PROFILER。启动后先查 /healthz 并确认确切 PID 拥有端口，再请求 /api/index 鉴权、POST /api/flyenv-macos-proof/_doc 写入标记文档，POST /api/index/flyenv-macos-proof/refresh 后用 POST /api/flyenv-macos-proof/_search 检索。SIGTERM 后等退出并确认连接关闭，另启同版本复用自己的专用数据目录并复查同一文档 ID。 [官方文档写入](https://zincsearch-docs.zinc.dev/api/document/create/) [官方检索](https://zincsearch-docs.zinc.dev/api/search/search/)

## 原版 Static 目录对应的官方资产

直接查询 FlyEnv 原版的 app=zincsearch、os=mac、arch=arm 或 x86，两者均找到 14 项。把每一项与 GitHub 该确切 tag 的 browser_download_url、实际资产名及 SHA 对照。归档基本名是 zincsearch_版本_系统_架构.tar.gz，系统列按官方文件名逐字保留。beta1–3 的摘要来自资产 digest；0.4.0–0.4.10 的已有项使用同标签 checksums.txt 的确切文件名条目。GitHub v0.4.11 只有源码包。 [官方发行目录](https://github.com/zincsearch/zincsearch/releases) [0.4.11 仅源码资产](https://github.com/zincsearch/zincsearch/releases/expanded_assets/v0.4.11)

| 上游标签 | 文件名系统部分 | arm64 SHA-256 | x86_64 SHA-256 |
| --- | --- | --- | --- |
| v1.0.0-beta3 | darwin | `44436ad257a5d3f42323a02e2ea5f77e7242022d19b96ce45dea0a58b04865b2` | `54edb17139a215c789eb4327ab9b590a94e60c37ff2aab12867b9043b7ac1a29` |
| v1.0.0-beta2 | darwin | `e47dc9bbf3b642df26078ff0739f02f5af994333cc18414052e62054342c02ff` | `a1f279cee9a5eb2de75bc8ea1c9e681f4c2018cc359549bcfd6a5d5fce92ca80` |
| v1.0.0-beta1 | darwin | `d0ed9c709451120af8728889f711f4127cf956d9b97220562d9030fac0cf56b9` | `75c403dcb3134e1d69f28057251b464011e7d7cc2b259fad70e45e323f26a18c` |
| v0.4.10 | darwin | `4458201fc76b01647d04efb948ab6012e60a8687fda79263cb3c594ff9c1b01d` | `bae39d3a2c232511e0527bb4b4793e0889107f85710d8670a38db6bb4ff08cc6` |
| v0.4.9 | darwin | `420f922c3d1f5dab47fbedbb34563eb71fedbae6140650193f43cd0b25640144` | `80ee136a99deb8683847a485eab8131d1f055b0da305bb5920e58524cb7d929d` |
| v0.4.8 | Darwin | `b713d1b87b8d0f4d4437718be5e5867a7a2d5b3f5a163b73a5492362e59286e7` | `aefdec7a1153896ffae5cf2f74b065d4c0dd395426f7bf6ee7d80069c4485d64` |
| v0.4.7 | Darwin | `379ecb341492a6b0c25d5d57a1bcb623ffbe7ecad0895deb495f98aa434ca26a` | `35c4212c7f903a43b453331aac410d6143f9cf9b0016bb130cd7d1945d11af94` |
| v0.4.6 | Darwin | `d8de3857f9210c2689840eb52baced6691e8ddd5ec4b1e1c283bbbe3bfe8ce34` | `050d738fbac9ac7f0dc5ec978c862ee317f7f488ae524cdcceb673b696644daa` |
| v0.4.5 | Darwin | `5b00d2a272fa68209587bc8cc7848632dccc1985328af2db06b9641ef9ef5b35` | `d3d2aca2079f5451b7fced64c341dfbb06bfd9a28e2bb045fb4e68bdcacf9d50` |
| v0.4.4 | Darwin | `e65f443e8cd19843930230e0ae72596d7f9c6ad4023ddf9708850e31faac271c` | `badfd66bff784afb72ff14f2bc20e042fd2085d536562aa895d68a2bbfe4fa20` |
| v0.4.3 | Darwin | `fb63df4db06d41397be3904953628413f48e0669585f62734f6b53cf98c3df75` | `e176e2a75449ed00ae95409976d2a90bab23b24400c081aa1913a5ff51f26f40` |
| v0.4.2 | Darwin | `115974a0e3623d85539c3374f9c1476ab11222de5b592836f70be7f52fbee33b` | `59488ac1a061ab589e894e13987b6b0c30b8694935e31fbbeabbb64e28dde5e3` |
| v0.4.1 | Darwin | `a64d8594cdcccbe46189facb8c81ace72ac3499215a6cac3529ce3a7cbb09e21` | `509fb2302778c4f6584f5b34f10f1eaa79e14556a84100b5f943a5d02e6d9f87` |
| v0.4.0 | Darwin | `e4a5131a6abc47b70b3ae2af3e523b8f0709d2367619c5419d7d204e0ed94ba4` | `b17806d2bd48018259fc58a4884d3334da05565f2cbbfaadb877c3b5076b4e34` |
