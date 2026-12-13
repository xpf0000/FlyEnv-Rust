# ZincSearch 原版 macOS 实拍

固定 FlyEnv c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。实际挂载原版 ZincSearch、ServiceManager、VersionManager、Conf、Log、Element Plus、Monaco、Tailwind 和主题。共享 renderer 用 elementPlusLocale=flyenv 启用原版 Main.vue 的 ElConfigProvider，并读取原版语言加载器。视口为英文浅色 1200×800 与简体中文深色 900×800，2× 缩放；侧栏占位分别为 280 和 45 点。

| 状态 | 英文浅色 | 中文深色 |
| --- | --- | --- |
| 停止 / 运行 | [停止](original-en-zincsearch-service-stopped.png) [运行](original-en-zincsearch-service-running.png) | [停止](original-zh-zincsearch-service-stopped.png) [运行](original-zh-zincsearch-service-running.png) |
| Static | [版本](original-en-zincsearch-version-static.png) | [版本](original-zh-zincsearch-version-static.png) |
| Env 配置 | [配置](original-en-zincsearch-config.png) | [配置](original-zh-zincsearch-config.png) |
| 两个顶级日志页 | [stdout](original-en-zincsearch-log.png) [缺失 stderr](original-en-zincsearch-error-log.png) | [stdout](original-zh-zincsearch-log.png) [缺失 stderr](original-zh-zincsearch-error-log.png) |
| 无安装 | [默认 Static](original-en-zincsearch-no-installation-default.png) [服务空表](original-en-zincsearch-no-installation-service.png) [配置](original-en-zincsearch-no-installation-config.png) [错误日志](original-en-zincsearch-no-installation-error-log.png) | [默认 Static](original-zh-zincsearch-no-installation-default.png) [服务空表](original-zh-zincsearch-no-installation-service.png) [配置](original-zh-zincsearch-no-installation-config.png) [错误日志](original-zh-zincsearch-no-installation-error-log.png) |

20 张截图和 20 条 DOM 布局记录全部通过，共 4 组请求和文件访问记录。运行态的夹具区分原版 run（已运行）与 running（操作进行中），并断言暂停状停止图标与重启按钮均在。Static 使用真实目录前五个名称。服务表故意将 beta3 安装行显示为 1.0.0，对齐原版探测正则只截数字的缺陷，后端包 URL 和 Static 标签仍是完整 beta3。配置内容从固定 fork 模板提取，私有数据路径和虚构口令为截图夹具。

每种语言验证五个顶级页、七列表头、Static 仅一种来源、空文案 No Data / 暂无数据，Error Log 缺文件时显示 No Logs / 当前无日志且文件工具禁用。配置页在有无安装时都只发 initConfig。运行的地球只向模拟 shell 发出默认、0.0.0.0、:: 与显式 127.0.0.2 地址的四个预期 URL。版本页刷新只用 Static，旁边可开官方发布页。模拟打开仅记录 URL，不实际开启浏览器或修改系统文件。

已安装时配置、两路日志均没有内层卡头，编辑器 y87 高615 点，英文 x303 宽866，中文 x68 宽801。原版工具栏 y710 高69 点。主表空文案的高度是 60 点。 [布局](layout.jsonl) [请求与文件事件](requests.jsonl) [目录和运行前置审查](../../../../reviews/zincsearch-pre.md)

从 FlyEnv-Rust 根目录复拍。相邻原版仓库预先有 Electron 与 Vite 依赖；探针用 Git 对象与 APFS 临时 clone，只在 scratch 创建输出。

```sh
python3 -B tests/parity/original-renderer/zincsearch-probe.py \
  --original-checkout ../FlyEnv \
  --screenshots-dir /tmp/flyenv-zincsearch-original
```
