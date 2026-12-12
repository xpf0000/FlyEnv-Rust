# PHP 和 PHP-FPM 入口前审

独立 reviewer php_tabs_pre 先在固定 c39c72d 提取 PHT1–PHT8 的入口和证据，后与[主清单](../modules/php-entry.md)对照。原版实测采用真实组件和隔离数据。未将 Windows 专属操作加入 macOS。

- PHT1、PHT2、PHT3 分开两入口的顶栏、列、菜单和首次加载。纠正盲审中“每次强制刷新”的表述。ServiceManager/setup.ts:199–202 的 true 是 retryDataDirectory，Module/Module.ts:210–247 明确区分 fresh。
- PHT4、PHT7 区分侧栏项目和 FPM 组。PHT5 采纳同版本多路径配置、CLI 和 FPM 分离、按目标重启，以及隐藏错误路径的行为风险。
- PHT6、PHT8 把共享来源与新建项目分别列出。已有 Composer 入口不能覆盖 PHP Projects、新建项目和 PHP 自身版本管理。独立校对进度见工作清单。

php_tabs_pre 复核上述三份材料后批准 PHT1、PHT2、PHT3、PHT5 的页签、服务表和行菜单接入。9a80af44 引入 fresh，常规挂载保持原缓存。错误行保留图标，缺路径或版本时不派发服务。其他子能力仍需专项对照和后审。
