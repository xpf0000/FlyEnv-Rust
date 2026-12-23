# MacPorts 目录过期提醒

macOS arm64，Rust 7dd3aa51 → 8fd615599593583dab3dda898d998154ca359857。用户要求去掉截图中建议运行 port selfupdate 的提醒。固定原版 c39c72df 的 src/fork/util/Version.ts 解析成功命令的标准输出，src/render/components/VersionManager/port/index.vue 直接展示版本表格。

仅在共享表格展示 MacPorts 成功结果时排除本机 macports.tcl 的索引超过两周提醒。其他警告、失败详情、缺管理器引导和 Homebrew 均沿用原逻辑。仅有该提醒的空目录仍显示无可用版本。未执行更新或修改包管理器。

- `python3 -B tests/ui/verify-nginx-catalog.py` 修改前能复现提醒。修改后混合警告仅保留其他诊断，空目录、非零退出、重试及包来源切换通过。
- `python3 -B tests/ui/verify-server-package-rows.py --modules nginx --mode system --screenshots-dir OUTPUT` 通过。真实 port search 仍输出该警告。[Nginx 表格](port-table.png)无提醒，nginx 1.28.0 行和安装操作保留。
- `python3 -B tests/ui/verify-mysql.py OUTPUT --scenario packages` 通过。[共享表格回归](port-mysql.png)取代 mysql/README.md 历史 P3 中关于过期警告可见的结论。本机 port search 显示 mysql57 5.7.44，/opt/local/lib/mysql57/bin/mysqld_safe 存在。
- `nsh check` 和 `python3 scripts/check-architecture.py` 通过。调试宿主已重载，未打包。仅验证 macOS。

PARITY module.mysql mysql.packages P3 8fd615599593583dab3dda898d998154ca359857 从 Homebrew 切至 MacPorts 后表头直接接版本行，未显示索引过期提醒。

PARITY module.mysql mysql.packages P1 8fd615599593583dab3dda898d998154ca359857 mysql57 的 5.7.44 行保持已安装和卸载操作，Homebrew 仍有四条预期公式及更新入口。
