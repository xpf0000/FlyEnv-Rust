# 外观偏好提交顺序独立后审

行为 `settings.language-commit`。审查者 visual。2026-12-12，macOS 15.0.1 arm64。**a9130f5 的英中外观偏好提交、冷启动读取失败恢复和原生托盘联动通过。** 从两个已校验的 ZIP 独立解包并验证本地签名。旧包 9fcd5da 与最终包各在三个私有根启动真实进程，以 PID 和 bundle ID 定位原生控件。最终 ZIP 的 SHA-256 为 f4a8c00712f1896c9929996506655c57c97b4252f54b9c42e0cab6d2c8001052，程序为 e757aaaab053460d359e29d37e4ee710ca1d0a68a1bd2df34a2791abf990edfc。[归档验收](../evidence/macos/release-preflight-a9130f5.md)

| 场景 | 9fcd5da | a9130f5 |
| --- | --- | --- |
| 启动时设置文件只有一个左花括号，点击绿色 | 坏数据被 en/system/绿色覆盖 | 收到失败通知，原文件仍然只有一个左花括号。 |
| 首读失败，恢复有效的 zh-CN/dark/Classic，再只改绿色 | 文件变成 en/system/绿色/Classic | 重新取得磁盘基线，zh-CN、dark、Classic 均保留，只更改强调色。 |
| 已读英文设置，以同名私有目录拒绝写入，再选简体中文 | 报错后英文 Language 已消失，保护断言失败。 | 设置页仍为英文。同一进程隐藏主窗，从真实状态栏打开 270×435 点 Modern 弹窗，英文 Show Main Window 恢复主窗。拒写目录为空，保存副本保留原英文设置。 |
| 恢复文件后重试 | 旧包负例结束。 | 成功落盘后，设置页显示中文，同一 Modern 弹窗出现「显示主界面」。选择 Classic 后，操作系统的原生状态栏菜单出现「显示主界面」，实际恢复主窗。中文退出确认后进程返回 0。 |

**读取代次和桥应答。** 初稿冻结树 7b6a216 的标准调度测试通过，但独立夹具在启动读失败后截获了基于旧内存的全量保存请求。最终树 fbbad0143172f07c4301d0519879a64ef7dd78ea 的标准调度测试及额外交错均通过。取消挂载的失败读取不会抛出下一代的通知；新的有效读取后，排队操作使用其已知值。曾经成功读取后若一次当前读取失败，下一次保存仍需重新取得磁盘基线。收到成功应答前，设置、应用语言、主题和托盘不会应用这次 patch。设置页、退出确认和托盘共享该状态，Rust AppLog 按磁盘语言读取。此次没有实测 AppLog 多语言文本。

固定原版 c39c72d 的实际语言资源和 LanguageCoordinator 用私有设置文件复跑。写入返回 ENOTDIR 后，原版 Vue 运行时及服务端已是 zh，而启动快照和磁盘仍为 en，菜单刷新与广播次数均为零。重试成功后才刷新及广播。新版保留失败前的已确认状态。本次裁决覆盖已接入的英文、简体中文与同一运行时的有序操作。原版 34 种语言、自定义包、跨进程协作、更多消费者和最终发行验收仍按清单推进。[原版实测程序](settings-language-pre.md)

```sh
node --experimental-transform-types tests/architecture/scheduling.mjs
python3 tests/ui/verify-packaged-onboarding.py --app "$app" --check-language-write-rejection --check-appearance-load-recovery
python3 tests/ui/verify-packaged-appearance-tray.py --app "$app"
```

归档保存在 dist/v1-preflight-macos-a9130f5。前两条正式用例覆盖排序、失败恢复和再次启动。独立签名包验收额外把冷读的未恢复、已恢复分在两个根，并从系统状态栏读取两种实际菜单。独立运行使用的单次测试驱动已整理为最后一个可复用脚本。
