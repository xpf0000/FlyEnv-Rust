# A8.1 已安装版本发现

macOS arm64 实机验证覆盖 Nginx 和 Redis opt-in。A7 的 Redis 只枚举 PATH 和自定义目录中的直接文件，将每个 PATH 行标为当前，接受任意非空 v=。同一隔离输入在 b1120ad 只返回 70.10.1 和 70.7.1，遗漏位于其他来源的两项。新实现取得 70.10.1、70.9.1、70.8.1、70.7.1，并在删除首个 PATH 目标后找到下个 PATH 项。[变更前后原始输出](evidence/A8.1/fixtures.log)

原版 c39c72df 的两个 allInstalledVersions 都经 versionLocalFetch、versionFilterSame、versionBinVersion、versionSort。9f8dd196 的多 Cellar 修复将临时前缀、nano 系列与备用推导加入公共发现。A8.1 将入口接到 flyenv-platform/discovery，共享目录深度、实际路径、安装根、Homebrew、PATH、来源及现有别名包装器识别。参考原版 fetchPathByBin 向上寻找 bin/sbin。保留 A7 对独立来源的优先级，保留失败候选不得成为可执行安装行的限制。[对照调查](LEGACY-ALIGNMENT.md) · [查询契约](VERSION-DISCOVERY-CONTRACT.md)

- Redis fixture 在独立测试进程设置 PATH、HOMEBREW_CELLAR、FLYENV_DATA_ROOT 与 HOME。实际文件覆盖非标准包目录、两层 FlyEnv 目录、版本化配方、真实路径复用、无效 v=、坏链接、保留别名和删除后的 PATH 切换。
- Nginx fixture 在自定义根的一层子目录发现 openresty 标识，接受 stderr，合并目录链接并检查配置指向私有数据根。替换为无关软件输出后刷新将该行移除，随后删除文件仍不会返回旧项。
- 使用新建私有数据根调用实际 AppContext 的 nginx.scan 和 opt-in redis.scan，再正常 shutdown。Homebrew Nginx 1.27.5、Redis 8.6.0 都是 PATH 当前项。另有两项独立旧 FlyEnv 安装 1.28.0 和 1.27.4。实测仅运行查询命令。[实机行](evidence/A8.1/real-scan.log)
- 两模块 discovery 集成测试通过。聚焦 Clippy、格式检查与静态架构结果见[门禁](evidence/A8.1/checks.log)。历史原版测试的执行范围见 A8.0。未在本阶段验证 Linux、Windows、MacPorts 安装、NanoBrew 安装或 CPU 架构专属发行包。Nginx/Redis 的原版候选发现没有架构筛选。Redis 仍限验证入口，本阶段没有更改 Supervisor、配置、权限或启停。
