# 窗口内导航与侧栏后置审查

行为 `shell.navigation`。独立 reviewer `inventory` 对照固定原版 `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`、六图、shell-pre 和实施清单，检查了 App.tsx、AppShell、Aside、TitleBar、Main、ModulePage、AppModules、模块选择和测试。裁定 **APPROVED（当前窗口内落地的导航与布局首段）**。

- 原版关键差异已经修订。侧栏常规 280 点，收起 45 点；<960 自动收起，960 起只恢复手动展开能力。退出取消保留窗口；应用日志和组控制在真实 owner 缺失时显示不可用，防止组开关误操作单个服务。原生通知历史有单独入口。菜单筛选按 OS、showItem 和分组，失效的活动注册回退首个可见项，Settings 独立保留；隐藏条目不注销其资源 owner。行开关与导航是两个独立按钮；有实际 provider 的行才执行真实操作。
- Nginx 的五个主标签按模块保留；只有加载当前选择后才确定是否进入 Version，在初始化之前用户手动切换时不强制覆盖。已选版本的跨页重入与语言/主题切换由 `tests/ui/verify-shell.py` 在隔离目录写入真实已选二进制路径并验证。原版启动组入口、尚缺版本页的 Redis 等未纳入此次通过统计。
- 独立执行 `nsh test tests/ui/ShellNavigation.test.tsx --target macos`，使用全新 FLYENV_POC_HOME，2/2 通过。第一项走实际 App.tsx，覆盖空选择进入 Version、重入、退出取消、959/960/961、Settings 和 Activity。第二项用共同 Aside 的双行 provider 验证开关不会改变当前页；它证明 UI 动作归属，服务运行本身仍须由对应模块 OS 工作流验收。另查 Registry.test.tsx 实际 1/1 及其可见性、删除、平台和归属断言。
- 另行从实际 App.tsx 运行宽→窄→恢复并点 Settings，以 1440×900 点和 959×640 点截取 2880×1800 及 1918×1280 的实际渲染内容并检查。宽图为正常顶部动作、模块选择、底部 Settings、页签与日志内容；窄图为纵向动作、纯图标导航、隐藏服务开关和有余量的页签。第一次独立探针假定放大窗口后会自动展开，超时；按原版语义在首次窄窗放大后显式展开，重跑通过。仓库另有正常英文浅色宽窗与中文深色窄窗图，见 `docs/v1/evidence/macos/shell-wide.png`、`shell-narrow.png`。
- NSH 报告测试截图采用进程内绘制。上述证据覆盖原生 AppKit 内容及控件事件；系统交通灯、真实鼠标拖动宿主窗口、多屏/全屏、托盘重新显示、系统级关闭与退出差异、Windows/Linux 仍待实机检查。用户显隐首启引导、真实 StartupGroup/AppLog 和第三方模块来源仍有独立 owner；这次不裁定完整 V1 壳层完成。
