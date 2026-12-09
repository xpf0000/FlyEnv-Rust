# Gate A6 · 第二模块、架构门禁与整体验收

起点 `e2cbed6`。终点为本报告所在提交 `Gate A6: validate isolated Redis and Nginx modules on macOS`。

1. Redis 实现独立注册、可执行版本探测、受限配置、回环服务与日志；以原版模块体系接入公共 ServiceManager、Conf、Log、Terminal 和已安装版本控制器。正式窗口继续展示原有未迁移状态。在隔离窗口中，实测 Redis 与 Nginx 同时工作、独立停止、配置修订与终端会话隔离。[源码与复现](SECOND-MODULE-VALIDATION.md)
2. 新增可执行依赖和 manifest 检查。负例覆盖 Cargo 包改名后的逆向依赖、环、TS 私有引用及路径别名。实际 NSH 测试通过 bridge 比较两个真实 provider 的 manifest。[静态门禁](../../scripts/check-architecture.py) · [运行时验证](evidence/A6/manifests-final.log)
3. 对 Nginx 探测、下载安装、停止回收、配置、日志、Homebrew、原生编辑器与 PTY、界面偏好和退出重跑历史断言。终端收窄锁范围以便一个会话结束时其他会话仍可读取。真实输入、Release 对照、截图差异与持续保留的条件见[回归报告](REGRESSION-REPORT.md)。
4. 更新项目 AGENTS、README、开发手册、映射与项目级 Skill，给出新增服务模块的原版依据、状态归属、注册接线与各层验证流程。Codex 在仓库级查询中发现并启用了该 Skill。[模块开发手册](ADDING-A-MODULE.md) · [Skill 发现记录](evidence/A6/guide/skill-discovery.json)

5. arm64 Release 构建并归档，解压后通过 `codesign --verify --deep --strict`，包含应用许可和 349 份第三方依赖索引项。首次 Release 和 manifest 测试各有一次编译错误：当时的 Cargo 调用在增加 tracing 声明前已经启动。用最终源码和锁文件重跑，打包和实际清单核对均通过。[构建](evidence/A6/package-final.log) · [解压验签与 SHA-256](evidence/A6/release-verification.json)

## 验收结论

**架构验收 CONDITIONAL；全产品技术选型 CONDITIONAL GO。** macOS arm64 的模块复用、真实服务和应用交付验证通过。ohmyrust strict 保留 42 项生成代码警告；Windows/Linux、特权 Helper、外部插件执行及面向公众分发仍需独立验证。系统级 Homebrew 安装/卸载未在用户机器上执行。[完整命令和退出码](evidence/A6/commands.jsonl) · [十项架构结论](ARCHITECTURE-REPORT.md)
