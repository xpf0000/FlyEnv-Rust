# macOS 旧版扫描目录、版本选择及备注前审

独立 reviewer `legacy_selection_pre` 从 FlyEnv c39c72d 的原版入口与历史修复调查。配置来自用户选中的旧 `user.json` 副本。安装目录单独识别，现有原生缓存继续负责版本探测。

| 数据 | 原版实际所有者与迁移边界 |
| --- | --- |
| 扫描目录 | `ServiceManager/customPath.vue` 按精确模块标识写 `setup.<flag>.dirs`，使对应探测失效。`fork/util/Version.ts` 读取相同键。d728f6a3 修复 cloudflared、postgresql、mariadb 曾错误借用其他模块的键。PHP-FPM 沿用 `php`。n8n 原版只读既定 npm、yarn、volta、nvm 与 PATH 入口。原生已经识别两个旧应用安装根、Homebrew、NanoBrew、MacPorts、PATH 和自定义目录。 |
| 保存的当前版本 | `store/app.ts` 写 `server.<flag>.current`。普通刷新可能自动保存首项，不能据此认定系用户手选。`core/Module/Module.ts` 的独占服务启动用 version、path、bin 匹配。迁移验证原生可信安装行的可执行地址、安装身份和完整版本，禁止把存在于备份的 PID 或服务标记变成运行态。MacPorts 的尾斜杠按路径语义比较。 |
| 包装器差异 | 原版 Apache 行可能保存 `apachectl`；原生使用守护进程。原版 MySQL 与 MariaDB 有启动包装器，版本由同安装的实际 daemon 返回。需要模块所有者提供同安装和同版本证据后才能映射，避免误选同版本的另一个引擎或安装。Redis 的配置主版本仍由日常服务动作读取已验证行推导。 |
| 版本备注 | `InstalledVersionNote.ts` 通过 localForage 保存 `flyenv-installed-version-notes`，索引包含模块、完整版本、规范化 bin 和安装路径。原版 `store/app.ts` 写配置时移除 `current.note`。普通 `user.json` 导入保留原生备注，旧备注需通过独立选中的 Electron 存储副本解析并验证复合身份。 |

原版 `scripts/homebrew-upgrade-refresh-test.ts` 核对新刷新不能取用旧并发结果，禁止顺带更改选择、PATH、别名、Hosts、备注或启动项。885e2c2b 删除前的 `043533fa:scripts/bin-version-cache-test.ts` 约束文件身份变化失效、成功才缓存及对应模块键。Homebrew 公式的 tap 归属见 d3728173，公式和显示版本相同不足以证明同一可执行文件。

从原版 c39c72d 临时副本执行刷新回归，三个断言组通过。历史完整缓存脚本直接重放在原版生命周期源码的字面断言失败。使用固定源码复跑该脚本的运行断言和三个模块键断言，退出码 0。原版工作树未写入。

实测以两个旧应用安装根、Homebrew/MacPorts、同版本不同 bin 和带空格目录为主。验证预览取消、无效或失效选择、预览后文件替换、来源并行完成、重复确认、已存选择保留及重开正常页面。复用原生探测缓存，对待导入的目录和选择先确认授权，回归检查探测次数和不带出服务启停、配置生成或 PATH 变化。
