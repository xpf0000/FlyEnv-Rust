# macOS Composer 独立前审

固定原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。独立审查 `composer_pre` 先从原仓提取 C1–C9，再核对[主审 CP1–CP9](../modules/composer.md)及原版实拍。认可 CP1–8 可以实施。CP9 仍需随 PHP/Host、MCP 与 SwooleCli 各自前审，未计完成。

- CP1、CP3。第四标签来自 PHP/Index.vue，用 VersionManager/all.vue 和 local。独立复跑 `composer_visual` 使用 `python3 tests/parity/original-renderer/composer-probe.py --screenshots-dir OUTPUT`，原始尺寸日志生成在 OUTPUT/composer-renderer.log。核对[原版截图与条件](../evidence/macos/original/composer/measurements.md)。原版 Maven 来源多两项。local/setup.ts 的文字高亮和勾分别判断，主审已修订。
- CP2。fork/module/Composer/index.ts、Version.ts、e771c376 以及 043533fa 的 bin-version-cache-test.ts。原版直接读 PHAR。保留正缓存、坏文件隔离和目录去重。CP4。719d99fd 引入按 phpBin 选择，38238324 的 macOS 分支保留回退。原版未主动加载 PHP。实拍默认选项是 Select，列表空绑定时显示别名。补入首开、同版本双路径、独立 CLI、系统分支、ID、失败和置顶断言。
- CP5、CP6。复用[PATH 与别名](path-alias-pre.md)，包括 ec122bef、0f40e5e6、59f3ac08、6fe1e4df、e2a58d0f 的修复与 renderer-operation-boundaries-test.ts。旧版先删后写、宽权限、未转义参数与吞掉链接失败不沿用。未找到启动就清理的调用。
- CP7。Base/index.ts、Composer/index.ts 和原版 Static。885e2c2b 删除前最后版本 043533fa 的 version-manager-online-cache-test.ts、version-manager-static-installed-sync-test.ts，单行失败不能刷新为未安装。主审只读请求原版公开目录得到 10 个 PHAR 版本。2.8.7 的 .sha256 返回 404，改用发行方 releases.pub 与 .phar.sig 经 openssl dgst -sha384 核实，发行公钥和 getcomposer.org/installer 的内嵌公钥一致。未运行安装脚本。此为来源调查，不是产品下载验收。
- CP8。a9c8714d 的 test/fixtures/homebrew-upgrade-smoke-host.ts 及现行 scripts/homebrew-upgrade-*。补最终卸载及刷新，使用受控包管理器，不改机器安装。CP9。现行 PhpProjectCreateController.ts 与旧项目脚本有差异，以实际调用为准。043533fa 的 php-project-directory-test.ts 检查移动及冲突保护。历史脚本仅核对断言。
