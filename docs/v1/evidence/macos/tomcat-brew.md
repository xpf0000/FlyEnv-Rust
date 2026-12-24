# Tomcat Homebrew 故障与升级验证

macOS arm64，原版 c39c72df，Rust 起点 75bc79e8。[真实系统包安装及卸载](tomcat.md)已完成，不重复写入。下面使用正式 App.tsx、真实 PTY、临时 HOME 和私有 Cellar，替换 brew 命令端点。升级及拒绝均是隔离场景。宿主 89e8f0cd0cba31e70afff19a281c72153d1712919fd06ca131209f2ddabc1645。Tomcat 无 MacPorts 或第三方 tap 入口。

```sh
export JAVA_HOME=$(/usr/libexec/java_home)
python3 -B tests/ui/verify-tomcat-upgrade.py --screenshots-dir OUTPUT
python3 -B tests/ui/verify-tomcat-upgrade.py --screenshots-dir OUTPUT --running "$T10"
```

- brewMixed 退出 0。批量 info 退出 1 后逐条查询，tomcat@9 缺元数据时[基础配方和 @10 可用](tomcat/tomcat-upgrade-mixed.png)，未知项不可安装。@10 仅 revision 过期，10.1.63 到 10.1.63_1。[预览取消](tomcat/tomcat-upgrade-preview.png) 无写命令。确认后在真实 PTY 返回 Permission denied 和 [Exited (7)](tomcat/tomcat-upgrade-refused.png)，旧 keg 保留。重试[成功](tomcat/tomcat-upgrade-success.png)后生成新回执，旧目录保留，[重扫](tomcat/tomcat-upgrade-refreshed.png)后升级操作消失且 @9 恢复。两次实际调用的目标均为 homebrew/core/tomcat@10。
- brewLive3 退出 0。在隔离 Cellar 内复制实际 10.1.63 的 libexec，确认监听 PID 72810 对应此目录和临时根。运行中确认卸载后[受管服务保护](tomcat/tomcat-upgrade-running-guard.png)拦截命令，PID 与文件不变。确认错误后由侧栏手动停机，确认端口已关闭，再次操作才到命令边界。夹具[明确拒绝](tomcat/tomcat-upgrade-manual-stop.png)，仅一条卸载命令，安装文件仍在。前两次探针未等待失败页退出或目录重载即切页，超时不计。
- brewSearch 退出 0。上列不带 --running 的命令增加 --failed-search。冻结宿主 6c0230d88c85d98cd8a0776c7d8fa1a368f69696ffe927e718e5bbfa00bdfcb1。隔离 search -q --formula 退出 1 后只调用 info --json --formula tomcat。[窗口显示搜索错误及基础配方 11.0.30](tomcat/tomcat-upgrade-search-failure.png)，无 @10 操作，无写命令。这是 75bc79e8 的 BrewLookup::Versioned 存量回退。原版 src/fork/module/Tomcat/index.ts 的搜索结果为空时不补基础配方。

## 用户决定后的复测

65bed120。用户选择「只查询搜索返回的配方，保留错误提示」。以上 brewSearch 是修改前反例。注册表仅 Tomcat 选择内部 VersionedSearch。使用 HOMEBREW_NO_AUTO_UPDATE=1 brew search -q --formula '/^tomcat(@[0-9.]+)?$/' 真实只读返回 tomcat、tomcat@9、tomcat@10。先前已授权且完成的安装及卸载均为当前搜索实际返回的 tomcat@10。后续授权、PTY 和系统写命令未改变。安装和卸载在 operation.rs 执行前重新查询搜索集合。升级按已选行在 upgrade.rs 以 v2 元数据和指纹重核，不重新执行 search。没有重做系统写入。

- [共享目录测试及影响](tomcat-brew-impact.md) 45/45，含结果仅有版本配方时不另查裸名，零结果、失败或异族名不执行 info，拒绝冒名 tap。定向 Clippy 通过。
- 三个窗口分别以以上命令、加 --failed-search、加 --running 运行，冻结宿主 ab04f175dba9bffa39755e137b0c32c48e3aeebd735039cb42990b006ab90ca3。第一次失败场景因宿主重载不计。brewErrorFrozen 退出 0，[搜索失败有提示且无行](tomcat/tomcat-upgrade-search-error.png)，仅 search 无 info、无写命令。brewNewMixed 退出 0，三项搜索结果批量失败后逐项查询，取消、拒绝、升级重试、回执刷新通过。brewGuardFrozen 退出 0，运行中的 PID 88484 未被卸载停止，手动停机后隔离卸载返回 7。升级和卸载的系统端点仍为夹具。
