# 设置 → 通用 · macOS arm64

2026-12-29，macOS 15.0.1 arm64，NSH 0.8.1，Node 24.14.0。参见[验收表](../../modules/settings-base.md)、[独立前审](../../reviews/settings-base-pre.md)和[独立后审](../../reviews/settings-base-post.md)。原版树 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`，原生起点 `a8715b64e8bbe9b2e6c9ee9defabbe160453200d` 和当时的未提交工作。本地开发宿主和 [ad hoc 测试包](settings-base/packaged.md)均使用隔离目录。未做 Developer ID 签名和公证。完整菜单对照需要本机已装 Homebrew 与 MacPorts。若任一缺失，交互用例会跳过对应菜单，双端对照会明确报告缺项。

## 对照步骤

只复查已归档的结果，无需运行应用。[原版测量](settings-base/settings-base-renderer.log)与[原生测量](settings-base/native.log)均含 46 组画面和两组拖动结果。另附 16 组原生文字列表。逐项核对从六个设置页签起至末尾的原始文本，剔除页签前的侧栏信息、宿主和端口。省略 `--srgb-profile` 即只检查几何、交互记录及截图尺寸。

```sh
D=docs/v1/evidence/macos/settings-base
python3 -B tests/parity/verify-general-layout.py --original "$D" --native "$D" --log "$D/native.log" --self-test \
  --srgb-profile "/System/Library/ColorSync/Profiles/sRGB Profile.icc"
```

重新采集时，先用仓库根的 `git status --short --branch` 核对工作区。Rust 使用 rustup 工具链、根 target 目录和两个编译任务。普通数据、旧版数据、NSH 窗口与用户目录均按用例隔离。原版通过 git archive 解出源码，使用 Electron、原版 Setup 组件、实际 Element Plus、SCSS 及浮动按钮。仅保留原版侧栏设置入口和顶部控件，模拟 IPC、语言和文件等边界。测试用北京镜像、默认 Homebrew 和关闭登录自启。原生使用真实侧栏，系统安装状态只读识别，镜像文字和可用性可随机器变化。可选的颜色比较使用 ImageMagick 和系统 sRGB 配置文件。

```sh
D="$(mktemp -d)"
export FLYENV_POC_HOME="$D/app" FLYENV_DATA_ROOT="$D/old"
export CARGO_TARGET_DIR="$PWD/target" CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0
python3 -B tests/parity/verify-original-renderer.py --views settings-base --screenshots-dir "$D/original"
python3 -B tests/ui/verify-settings-base.py --screenshots-dir "$D/native" >"$D/native.log" 2>&1
python3 -B tests/parity/verify-general-layout.py --original "$D/original" --native "$D/native" --log "$D/native.log" \
  --srgb-profile "/System/Library/ColorSync/Profiles/sRGB Profile.icc"
```

| 状态 | 1200 × 800 英文浅色 | 800 × 600 中文深色 |
| --- | --- | --- |
| 顶部 | [原版](settings-base/original-general-1200-top.png) · [原生](settings-base/native-general-1200-top.png) | [原版](settings-base/original-general-800-top.png) · [原生](settings-base/native-general-800-top.png) |
| 中段开关 | [原版](settings-base/original-general-1200-middle.png) · [原生](settings-base/native-general-1200-middle.png) | [原版](settings-base/original-general-800-middle.png) · [原生](settings-base/native-general-800-middle.png) |
| MacPorts 预览 | [原版](settings-base/original-general-1200-preview.png) · [原生](settings-base/native-general-1200-preview.png) | [原版](settings-base/original-general-800-preview.png) · [原生](settings-base/native-general-800-preview.png) |
| 末行 | [原版](settings-base/original-general-1200-bottom.png) · [原生](settings-base/native-general-1200-bottom.png) | [原版](settings-base/original-general-800-bottom.png) · [原生](settings-base/native-general-800-bottom.png) |
| 同时编辑 | [原版](settings-base/original-general-1200-both.png) · [原生](settings-base/native-general-1200-both.png) | [原版](settings-base/original-general-800-both.png) · [原生](settings-base/native-general-800-both.png) |
| 快设已保存 | [原版](settings-base/original-general-1200-quick.png) · [原生](settings-base/native-general-1200-quick.png) | [原版](settings-base/original-general-800-quick.png) · [原生](settings-base/native-general-800-quick.png) |

## 菜单和悬停

| 状态 | 1200 × 800 英文浅色 | 800 × 600 中文深色 |
| --- | --- | --- |
| 语言菜单 | [原版](settings-base/original-general-1200-language-menu.png) · [原生](settings-base/native-general-1200-language-menu.png) | [原版](settings-base/original-general-800-language-menu.png) · [原生](settings-base/native-general-800-language-menu.png) |
| 主题菜单 | [原版](settings-base/original-general-1200-theme-menu.png) · [原生](settings-base/native-general-1200-theme-menu.png) | [原版](settings-base/original-general-800-theme-menu.png) · [原生](settings-base/native-general-800-theme-menu.png) |
| Homebrew 菜单 | [原版](settings-base/original-general-1200-brew-menu.png) · [原生](settings-base/native-general-1200-brew-menu.png) | [原版](settings-base/original-general-800-brew-menu.png) · [原生](settings-base/native-general-800-brew-menu.png) |
| MacPorts 菜单 | [原版](settings-base/original-general-1200-macports-menu.png) · [原生](settings-base/native-general-1200-macports-menu.png) | [原版](settings-base/original-general-800-macports-menu.png) · [原生](settings-base/native-general-800-macports-menu.png) |
| 刷新语言包提示 | [原版](settings-base/original-general-1200-settings-language-refresh.png) · [原生](settings-base/native-general-1200-settings-language-refresh.png) | [原版](settings-base/original-general-800-settings-language-refresh.png) · [原生](settings-base/native-general-800-settings-language-refresh.png) |
| 语言目录提示 | [原版](settings-base/original-general-1200-settings-language-folder.png) · [原生](settings-base/native-general-1200-settings-language-folder.png) | [原版](settings-base/original-general-800-settings-language-folder.png) · [原生](settings-base/native-general-800-settings-language-folder.png) |
| 使用代理提示 | [原版](settings-base/original-general-1200-settings-use-proxy-label.png) · [原生](settings-base/native-general-1200-settings-use-proxy-label.png) | [原版](settings-base/original-general-800-settings-use-proxy-label.png) · [原生](settings-base/native-general-800-settings-use-proxy-label.png) |
| 快速设置提示 | [原版](settings-base/original-general-1200-settings-fast-proxy-label.png) · [原生](settings-base/native-general-1200-settings-fast-proxy-label.png) | [原版](settings-base/original-general-800-settings-fast-proxy-label.png) · [原生](settings-base/native-general-800-settings-fast-proxy-label.png) |
| 当前代理提示 | [原版](settings-base/original-general-1200-settings-proxy-label.png) · [原生](settings-base/native-general-1200-settings-proxy-label.png) | [原版](settings-base/original-general-800-settings-proxy-label.png) · [原生](settings-base/native-general-800-settings-proxy-label.png) |
| 强制启动说明 | [原版](settings-base/original-general-1200-force-start-help.png) · [原生](settings-base/native-general-1200-force-start-help.png) | [原版](settings-base/original-general-800-force-start-help.png) · [原生](settings-base/native-general-800-force-start-help.png) |
| 登录自启说明 | [原版](settings-base/original-general-1200-auto-launch-help.png) · [原生](settings-base/native-general-1200-auto-launch-help.png) | [原版](settings-base/original-general-800-auto-launch-help.png) · [原生](settings-base/native-general-800-auto-launch-help.png) |
| 服务自启说明 | [原版](settings-base/original-general-1200-auto-start-help.png) · [原生](settings-base/native-general-1200-auto-start-help.png) | [原版](settings-base/original-general-800-auto-start-help.png) · [原生](settings-base/native-general-800-auto-start-help.png) |
| 启动隐藏说明 | [原版](settings-base/original-general-1200-auto-hide-help.png) · [原生](settings-base/native-general-1200-auto-hide-help.png) | [原版](settings-base/original-general-800-auto-hide-help.png) · [原生](settings-base/native-general-800-auto-hide-help.png) |
| 托盘样式说明 | [原版](settings-base/original-general-1200-tray-style-help.png) · [原生](settings-base/native-general-1200-tray-style-help.png) | [原版](settings-base/original-general-800-tray-style-help.png) · [原生](settings-base/native-general-800-tray-style-help.png) |

## 其他窗口和测量结果

| 窗口 | 顶部 | 底部 |
| --- | --- | --- |
| 959 × 720 中文浅色 | [原版](settings-base/original-general-959-top.png) · [原生](settings-base/native-general-959-top.png) | [原版](settings-base/original-general-959-bottom.png) · [原生](settings-base/native-general-959-bottom.png) |
| 960 × 720 英文浅色 | [原版](settings-base/original-general-960-top.png) · [原生](settings-base/native-general-960-top.png) | [原版](settings-base/original-general-960-bottom.png) · [原生](settings-base/native-general-960-bottom.png) |
| 1519 × 934 英文深色 | [原版](settings-base/original-general-1519-top.png) · [原生](settings-base/native-general-1519-top.png) | [原版](settings-base/original-general-1519-bottom.png) · [原生](settings-base/native-general-1519-bottom.png) |

原生窗口补充状态见[法语](settings-base/native-general-1200-french.png)、[换源预览](settings-base/native-general-1200-macports.png)、[工具抽屉](settings-base/native-general-1200-tools.png)和[助手](settings-base/native-general-1200-assistant.png)。本组使用回环测试地址和预置绿色强调色。

46 组同状态 PNG 和两端布局日志对照通过。其中 16 组为正文及代理状态。718 个框的最大横向偏移 0.4375、纵向偏移 0.25、宽度差 0.8671875、高度差 0 点。比较覆盖展开和折叠侧栏下的正文、全部 14 张卡片、两列选择器、语言与换源按钮、代理标签、输入与两套操作按钮、开关、托盘单选组及各选项、末行修复按钮和浮标。正文位置不能用固定窗口像素替代。NSH 会虚拟化屏幕外子项，超出视口时允许缺失，但每种宽度的卡片、选择框、开关和代理常规按钮都须测到。整窗仍能看到侧栏活动记录入口、字体和阴影差异。开发宿主可能报告窗口服务器图片为空并改用进程内绘制，无法据此证明合成器阴影像素一致。

正文逐字核对 329 处标题、标签、页签、按钮及选择框文字。311 个文字框完全可见，18 个与上下边界相交。用原版正文全文和每个控件的所在卡片及横纵坐标复核阅读顺序。13 组全文一致，800 点顶部的末 6 项及 959、960 点顶部各末 2 项在视口外，原生未挂载，其余依次相同。完整工作流通过后，用同一份生产代码加上文字采集，运行 `verify-settings-base.py --capture-only` 重取正式对照。四张补充图来自完整工作流。

20 组悬停提示逐字对照。最大横向偏移 1、纵向偏移 0.6015625、宽度差 1.5234375、高度差 0.6015625 点。原生语言刷新、目录与三行代理标签按 600 毫秒延迟显示，前两项在上方，代理说明在下方。强制启动、登录与服务自启、启动隐藏、托盘样式为带边框的说明框。最早发现的英文强制启动说明少了 25 点宽度，复测与原版同为 1200 点。

8 组菜单对照语言、主题、Homebrew、MacPorts 的全部 114 项文字、次序和选中状态。每一项均在可见时读取其无障碍选中标志，并核对唯一选中项。原生用 Home、Page Down 与 End 收集虚拟列表中的选项，按 Esc 只关闭菜单。初始选中行和可测行间距的纵向差 0、横向偏移 0、文本框加两侧内边距后的宽度差最大 0.5 点。检查可见行数和弹出箭头位置。原版外框含边框最大高度 276 点，原生列表限制在 274 点。英文最长的 Homebrew 源选项此前会挤成两行，实测修正后保持单行。额外以 800 × 600 在页面中部打开 MacPorts 菜单，菜单翻至上方，箭头跟随。

2 组 MacPorts 预览比较说明、两条路径、两个只读框、终端按钮和留白，共 14 个区域。横向偏移 0，最大纵向偏移 0.75、宽度差 0.6796875、高度差 0.5 点。原版用内存中的样例返回两份预览，执行原版 Controller.prepare。原生读取已安装 MacPorts 配置，预览时不执行 sudo。两边只对照初始可见的说明、位置和交互。样例长度与系统文件不同，滚动条长度不作等同结论。

原生最初提前显示了终端，英文按钮上移约 18 点。改为保留 256 点透明空间，使用原版 24.5 点段落行高、21 点输入行高。两边从第一个框向下拖 32 点，再将第二个框向上拖 120 点。两框高度由 136、136 改为 168、136，再改为 168、31，文字不变。原版右下角向内 4 点会命中页面滚动条，改到内侧 12 点。原生手柄过于靠右时可见但无法拖动，调整响应范围后在两种宽度复测。在原生两种窗口逐框检查只读状态，尝试键入 x 后文字仍与快照相同。全程断言没有终端控件，系统两配置文件逐字节不变。

324 处纯色采样覆盖页面、面板、输入框、选择框、开关、单选项、代理操作、换源与修复按钮和预览留白。AppKit 截图携带显示器颜色配置，Electron 按 sRGB 解读。统一到 sRGB 后，取各中心点周围 3 × 3 像素的众数，RGB 单通道差最大为 1，阈值 2。未改写截图原文件。

初版断言给托盘组写死 32 点，漏掉了原版实际 30 点的高度。改用两枚单选按钮的原始尺寸后，中文底部出现 `height, 30, 32`，卡片也多出 2 点。另测到代理按钮没有覆盖上下边框，点击高度只有 30 点。修正后托盘卡片为 90 点、单选为 30 点、代理操作为 32 点。切换语言和编辑状态均按原版复测。

`--self-test` 从正常日志逐次只改一项。选择框偏移、托盘卡片和组高度各错 2 点、代理复制和编辑确认高度各少 2 点、修复按钮变宽、丢失一个 Cancel、互换复制和编辑、重复取消、插入额外项、跨行挪动同名按钮、截去底部仍可见的标题、语言漏选、MacPorts 多选、箭头缺失、说明改字、终端按钮上移、拖动无效共 18 项均在对应断言处被拒绝。

## 正反验证

- SGB01、04、06、10–12。普通 `App.tsx` 从侧栏进通用，初次访问不写文件。无配置首开时核对代理与强制启动关闭，两枚浮标和自动检查开启，服务自启与隐藏关闭，托盘为现代。偏好文件损坏时原字节未变，修复后重试仅改主题，保留恢复的语言、托盘与强调色。两行代理同时进入编辑，回车不提交，手填与快设交叉取消，复制有成功反馈，开关关闭仍保存文本。开关变化控制两枚浮标、单枚占位、两种抽屉的打开与关闭。在 1200 和 800 点宽度分别滚到中部，从两枚浮标进入，抽屉占 90% 宽度、对应按钮隐藏，按 Esc 返回后强制启动开关仍位于 y=347，值和偏好文件保持不变。在助手输入 site，从匹配的建议进入并选择 404，收到原版提示。关抽屉后重开仍有回答，点清空后回答消失。切换主题和强制启动后重开，强调色和编辑器字段仍在。原版清单以外的通用入口不可见。在临时目录用 `live_window` 启动 `tests/ui/LegacyImportCapture.tsx`，两个旧版导入对话框均能打开和取消。复用同一目录启动 `App.tsx`，两个控件数量均为零。屏幕处于锁定状态，本轮未再操作前台 AppKit 文件选择器。
- SGB02–03。法语、`zh_TW`、`pt_BR`、`zh-CN` 与自定义 `zz` 成功切换。三项别名写回 `zhhant`、`pt-br`、`zh-CN`，改词典后刷新，损坏后仍显示最后成功文本，修复后重开读到新文本。将偏好文件临时换为目录制造真实拒写，仍显示中文，恢复后检查上一次保存。内置 34 项资源逐一读取，模板只补缺，链接、目录名不一致及无效命名空间有反例。删去当前自定义包显示名的反例最初报错。修正后该包从下拉列表消失，仍能以匹配目录的 lang 加载，lang 不匹配则拒绝。重开后逐页检查 34 个内置项和三个别名，37 项全部未选中，弹出箭头仍可见。
- 在固定原版 LanguageRepository 的临时语言目录放入 `zh`、`zh-CN`、`en`、`pt_BR` 和 `zz`。自定义列表只返回 `pt_BR`、`zh-CN`、`zz`，选择 `zh-CN` 时按内置 `zh` 加载。Rust 最初过滤掉了 `zh-CN`，修正后 6 个语言测试通过。正式窗口选择 Alias zh-CN，再打开菜单确认内置简体选中、自定义别名未选中。
- SGB03 排序。以原版 LanguageRepository 在英文环境中读取八个临时子目录。原生最初将 `BB` 排在 `aa` 前，将 `qq-2` 排在 `qq_5` 前。修正后顺序均为 `aa aX BB qB qq_5 qq-2 qqa zz`。用例覆盖常见 ASCII 语言码，不代表所有地区的 Unicode 排序。
- SGB03 文件夹。执行 `python3 -B tests/ui/verify-settings-language-folder.py`。在已有 Finder 自动化权限的终端，中文与法语设置分别生成 zh 和 en 模板，两次打开各自的目录。四次都核对了新 Finder 窗口的目标 URL 和临时标记，关闭后没有残留测试窗口。两个模板各 47 个命名空间及 index.json 均与资源一致。改写 base.json 并删除 setup.json，第二次打开仅补缺，保留编辑的原始字节。改成指向另一临时目录的符号链接后，页面显示错误，目标目录仍为空，偏好未改。初测时锁屏环境中的辅助功能接口未提供窗口文档路径，改为核对 Finder 返回的实际目录和窗口 ID。
- SGB05。Rust 测试以回环 HTTP 服务捕获 CONNECT，实际子进程回读代理变量。检查启用、关闭、重开、两实例隔离及拒绝任意命令。临时 brew 强制要求代理和镜像同时存在，原实现在并行的 --prefix 和 info 上丢失配置。修正后 --prefix、--cellar、info、outdated 四路均通过。升级、保留版本与清理命令保留原标志。重复变量按原版 JS 对象语义保留第一次出现的顺序并采用最后一次赋值。原版 parseProxyConfigCommand 的 Shell 清空值、PowerShell 后覆盖值反例分别选择第二个和第一个 URL。修正前解析结果含重复键，修正后两例均通过。仅从安装发现的登录快照提取三个镜像变量。覆盖共用客户端和包管理路径，未验证外部代理、SOCKS 和每个模块的专用网络客户端。
- SGB05–06。以固定提交的 `shared/installProxyEnv.ts` 为准，用 631 个地址分别生成 macOS、Linux 和 Windows 命令。正常地址、ASCII 符号组合、引号、换行和多字节字符共 1,893 条逐字相同。在临时 Rust 工程直接加载本次解析器，与原版函数的键值对和顺序比对。第一批 1,330 条曾有 22 处差异，来自 BOM、U+0085 和非 ASCII 字符接 export。第二批 1,386 条混合引号与分隔符曾有 66 处差异，原版按先 Shell 后 PowerShell 的顺序去除前缀。修正后两批差异均为零。长期回归见 [proxy.rs](../../../../crates/application/src/settings/proxy.rs) 中的 `pasted_assignments_follow_javascript_whitespace_and_word_boundaries` 和 `repeated_assignments_keep_the_first_position_and_last_value`。
- SGB07–09。MacPorts 实际主机仅预览，切换页签后仍有快照，逐字节对比系统两配置未变。临时目录生成全部 14 个源的双文件配置。非提权 install 分别检查成功、第一份失败、未知与保留第二份结果。真实 PTY 测试回执丢失、会话已关闭、重读和回收。Homebrew 临时 Git 仓库和用户启动文件覆盖六个源、保留其他内容、链接拒写及独立步骤。模拟一个启动文件拒写后，Git 远端虽已正确，重试仍须检查失败项。修复后两份文件均只出现一次对应变量。未写真实仓库、Shell 配置或系统镜像。
- SGB08–09 的补充反例覆盖 CRLF、多字节字符和 U+2028、U+2029 分隔符。连续两次丢弃预览回执后，恢复先前可见预览的内容，原文件被外部改动时也不重算。成功换用新的预览后旧令牌失效。应用退出释放当前临时目录。
- SGB13。开关持久化和重开由正式窗口检查。启动回调由 scheduling.mjs 计数。settings-base.mjs 用替身验证关闭不请求、无可用版本、异常、取消和两条外链。NSH 0.8.1 的 runtime/updater.rs 在缺少宿主或配置时直接返回空结果。当前 nsh.json 未声明 updater。原件未请求发布清单。另在[测试包副本](settings-base/packaged.md#sgb13-自动检查更新)内实测 7 个回环分支，只有匹配新版出现提示框，两次 Esc 均取消。未打开发行链接，未将 Electron 地址作为原生更新源。
- 更新器使用与 runner 一致的 `nsh-updater 0.8.1` 做独立离线复核。令 Config 的 id 为 com.flyenv.native.poc、version 为 0.1.0，github 为 test/native。在临时 Rust 程序中向 `Config::check(bytes, None, target)` 传入含 id、version 和 platforms 的内存清单，目标 URL 使用保留域名 native.invalid。macos-aarch64、macos-x86_64、windows-x86_64、linux-aarch64、linux-x86_64 均只在 0.2.0 且目标匹配时返回该链接。同版本、0.0.9、目标不匹配均为空，非法版本报错。把 id 改成 org.example.another-app 后仍返回新版，符合 NSH 为更名保留的兼容行为。正式发布前必须实际核对渠道归属。
- SGB14–16。未签名开发宿主查询登录项时固定返回关闭。本轮未更改真实 macOS 登录项。系统成功后保存、拒绝、过期读取、偏好失败不重放由控制器测试注入。刚打开隐藏开关时主窗仍可见，重启复用该文件后主窗口保留且 visible 为 false。另用 AppKit 和 CoreGraphics 按专属测试 PID 检查，连接 NSH 测试器前后在屏幕上的普通窗口均为 0。托盘恢复的顺序由控制器验证。另在 TrayProbe 的真实 AppKit 宿主调用 applyStartupVisibility 后等待 1.5 秒再调用正式的 showMain，先观测 visible 为 false 后回到 true，窗口列表仅含原 main。按该实窗宿主的 PID，另以 NSRunningApplication 和 CoreGraphics 观察启动、隐藏、恢复。PID 71976 的激活策略为 prohibited → accessory → regular，屏幕上的普通窗口数依次为 1、0、1。此处由驱动发出恢复命令。另在[本地包](settings-base/packaged.md#启动隐藏与系统托盘)用真实状态栏菜单和面板恢复主窗及 Dock 策略。
- SGB17–18。切换经典、现代，检查偏好回写与重开。帮助程序沿用既有权限控制器和平台组件，未提交真实管理员授权。NSH 的三端 General 控件夹具从独立剪贴板回读了已确认命令，值与快速地址不同。Windows、Linux 未上机。另见[Windows 控件](../windows/settings-base.md)与[Linux 控件](../linux/settings-base.md)。

## 帮助程序与换源

- 按[帮助程序对照流程](helper.md#同状态界面和操作)生成原版 renderer log。在 `tests/ui` 下，`verify-helper.py` 通过 3 个正式 macOS 窗口和 5 个侧栏断点。`verify-helper-dialogs.py` 指向同份原版日志，1200、800、1519 三种宽度共 66 个状态和 6 个终端网格均通过。`verify-helper-windows-context.py` 通过 21 个状态，`verify-helper-messages.py` 通过 30 个消息状态。Windows 标题提示在 1200 宽时最初为 x=294，原版 x=297。补齐帮助标题字距后为 x=297.5。多截图耗时超过驱动的单步 30 秒时，分两段附加同一个窗口，保留所有原版坐标断言。Windows、Linux 部分使用 macOS 原生宿主中的平台夹具。
- 在常规窗口，只选择新的 Brew 源再切回当前源，按钮依次为禁用、可用和禁用，未按切换。另用系统 sandbox-exec 对测试进程隐藏本机的 brew、port 与系统 MacPorts 配置，两个选择框及切换按钮都不可用。测试器通过 `role:combobox` 检查真正的控件。外层 testID 只用于定位，读它的 enabled 会把禁用的选择框误报为可用。
- `python3 -B tests/ui/verify-settings-brew.py` 在独立 HOME、临时 Git 仓库和假 brew 可执行文件下从 `App.tsx` 点击切换。仓库不可读时选择框可用，六项均未选中，切换按钮禁用。测试器只允许回环网络，拒绝读外部 brew 和写外部启动文件、Git 配置。启动前先用同级临时目录确认限制有效。改成清华源，重开回显后恢复默认，分别核查两个启动文件和主库、core、cask 的 origin。两次均成功，偏好不变，没有操作个人 Homebrew。

## 服务与托盘的连续验证

从通用页连续切换托盘风格、显示主窗和切换菜单语言的系统实测，以及面板失焦、经典菜单 15 项边界，见[开发宿主与测试包](settings-base/packaged.md#sgb17-同一进程切换和失焦)。

先执行 `cargo test --locked --offline -p flyenv-application --test helper live_helper_check_only -- --ignored`，只读确认已有 Helper 正常。然后执行下列用例，不安装或修复 Helper。

```sh
python3 -B tests/ui/verify-tray-lifecycle.py --redis "$(command -v redis-server)" --with-auto-start --panel-screenshot "$D/panel.png"
```

- SGB15、17。Redis 8.6.0 第一次在 127.0.0.1:57378 响应，隐藏普通窗口后 PID 81150 保持。经典选择在重开后保留，现代面板在第二个 AppKit 窗口绘制。脚本用系统自带的 osascript 在专属测试进程观测 NSRunningApplication。PID 82269 的策略依次为 2、1、0。
- 从正式界面创建仅含私有 Redis 的默认组，点击通用的自动启动服务后 PID 81702 监听该回环端口。退出后旧进程停止，下一次启动无需点击即可得到 PID 81963。每次由 PID 文件、PING/PONG 和 lsof 联合确认。
- 切换页签、关闭自动启动服务没有停止或重复启动这个进程。退出后端口释放。再次重开未启动保存的默认组。测试范围限私有目录，没有调整个人启动组。

## 命令记录

- `python3 -B scripts/bundle-locales.py --check ../FlyEnv` 从固定提交读取 34 个语言包，76 个原版文案键共 2,584 项均非空，归档内容、语言列表、双语回退与两份镜像表相符。在临时副本把 pt-br.json 换成空对象后命令正确拒绝。
- `python3 -B scripts/check-wire.py --write --self-test` 通过，102 个 DTO/枚举及 651 个模块方法。越界终端尺寸、未知枚举和旧版偏好输入另有测试。
- `python3 -B scripts/check-architecture.py`、`--self-test`、`--runtime` 通过。模块边界、注册信息和反例均受检查。
- `cargo test --locked -p flyenv-application -p flyenv-core -p flyenv-platform --lib -- --test-threads=2` 分别通过 182、126、64，忽略 11、1、0。包含设置、语言包、代理、Brew、MacPorts 和登录环境测试。重复代理变量的顺序及最后赋值已在应用库内复测。
- `cargo test --locked -p flyenv-application --test runtime --test editor_preferences --test onboarding -- --test-threads=2` 通过 7。另跑 `cargo test --locked -p flyenv-frp -p flyenv-kafka -p flyenv-ntp-server -p flyenv-node -p flyenv-terminal --lib -- --test-threads=2` 通过 90，忽略 5。
- `node --experimental-transform-types tests/architecture/settings-base.mjs` 及同目录的 `scheduling.mjs`、`startup-groups.mjs`、`tray-placement.mjs`、`helper-messages.mjs` 通过。MacPorts 回执第一次丢失的反例在修复前得到两个 unknown，修复后重读得到 completed 和 failed，未重复安装。30 秒预览超时使用注入的定时器。
- `python3 -B tests/ui/verify-editor-settings.py --screenshots-dir "$D/editor"` 和 `verify-shell.py --screenshots-dir "$D/shell"` 通过。NSH 的 `tests/Gate0.test.tsx` 和 `tests/ui/EditorCommands.test.tsx` 均以 `--target macos` 通过。
- `ShellNavigation.test.tsx` 先复用了已选 Nginx 的数据，空目录中也发现了本机 1.27.5，均停留在错误日志页。用 `verify-shell.py` 确认已选时的保留行为。另用新目录与系统 sandbox-exec 仅限制测试进程读取该安装，未生成 nginx-preferences.json，未选版本的 2 项断言通过。可按下方示例复测没有安装的分支。
- 原版较早的 `043533fa41973ca81e9bb3863a99314fb637bbe3` 保留后来被删除的测试。在临时解出的旧树用 `node --import tsx scripts/<名称>-test.ts` 运行 language-repository、language-coordinator、language-renderer、proxy-config-command、macports-source-controller、macports-source-terminal 六项均通过。实际行为仍以固定原版提交为准。
- 为虚拟化的语言菜单更新了打包回归中的 End 键操作。`swiftc tests/ui/packaged-application.swift -o "$D/packaged-test-driver"` 编译通过，未执行前台语言菜单的按键测试。
- `node tests/parity/verify-original-settings-ui-about.cjs ../FlyEnv` 通过。原版网络响应由离线适配器提供。
- `cargo clippy --locked -p flyenv-application -p flyenv-platform -p flyenv-core -p flyenv-frp -p flyenv-kafka -p flyenv-ntp-server -p flyenv-node -p flyenv-native --lib --no-deps -- -D warnings` 通过。修改的 Rust 文件单独运行 `rustfmt --edition 2024 --check --config skip_children=true` 通过。全目标检查另有 json_converter.rs 与 wire/ai_cli.rs 的存量诊断。全仓 `cargo fmt --all --check` 的差异与任务开始时相同，涉及 schema.rs、caddy_service.rs、ai-cli/src/lib.rs 和 PHP 的 approval.rs。
- `ohmyrust doctor --json`、`ohmyrust deps --cwd "$PWD" --json` 通过。全仓 `ohmyrust audit --cwd "$PWD" --json` 未通过。对照起点，错误数均为 87。Dock 接口改用 `DockVisibility` 枚举后，逐文件逐规则比较，手写改动没有新增诊断。警告由 228 增至 270，新出现的 42 条 `ALLOW_WITHOUT_REASON` 均来自自动生成的 NSH 文件。未手改生成文件。
- `python3 -B scripts/test-check-migration.py` 的 55 项自测通过。用检查器的 load_behaviors、check_behaviors 与固定原版 git ls-tree 单独核对设置与语言两包共 20 条，其中 18 条明确关联 settings.base。
- `nsh check`、`nsh build --out "$D/build"` 通过。应用包含 232 个资源，NSH 提示跳过不支持的 @font-face。使用 `nsh test` 分别运行 `tests/ui/GeneralPlatforms.test.tsx`、`WindowsHelper.test.tsx`、`WindowsCommand.test.tsx`，通过 3、20、7 项。平台模拟的剪贴板、权限控制器和实际系统动作分别记录。
- 依据控件、配置、终端、抽屉与系统目录操作，给 `--plan settings.base` 和 `--probe settings.base` 各追加 `--include ui --include interaction --include dynamic --include files --include batch --include service --include messages --include config --include tasks --include terminal --include cache --include wire --include drawer --include panels`。将 `--probe` 的结果输出到[公共探针记录](settings.base-probes.json)，ConfigActionsReview、ConfigScrollbar 与 TerminalProviders 均退出 0。其他条件须以业务用例另证。
- `python3 -B scripts/check-migration.py --plan settings.base` 识别 SGB01–18，missingBehavior 为空。目标 `--target settings.base --self-test` 未通过，缺少最终验收文件。原生更新和平台实测未完成，当前工作区无对应已验开发提交，没有为此填写通过记录。全局检查及 `--self-test` 均在 `module.apache/apache.foreground-service` 的既有独立后审处停止。还原 Rust 起点含原有未提交改动后复现了完全相同的第一项失败。

### 本机未发现 Nginx 时的侧栏断言

```sh
mask='(version 1) (allow default) (deny file-read* (subpath "/opt/homebrew/Cellar/nginx") (subpath "/opt/homebrew/opt/nginx") (literal "/opt/homebrew/bin/nginx"))'
FLYENV_POC_HOME="$(mktemp -d)" sandbox-exec -p "$mask" "$(command -v nsh)" test tests/ui/ShellNavigation.test.tsx --target macos
```

此处仅覆盖本机的 Homebrew 安装。其他目录存在可用 Nginx 时，先按[开发手册](../../../DEVELOPMENT.md)核对实际扫描结果。
