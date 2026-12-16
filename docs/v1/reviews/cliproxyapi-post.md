# CLIProxyAPI 独立后审 · macOS

cliproxy_post 比对工作树、原版、测试和运行日志，cliproxy_visual 比对独立原版窗口与 NSH 截图。

- CPA5。首轮窗口在安装后找不到收据，后审定位共享 Publisher 的 BIN 同时决定缓存和目录前缀。分离 cliproxyapi 和 EXECUTABLE cli-proxy-api，前端 removal 与 discovery 同步。再次运行 7.2.113 两语言成功，包含运行中卸载。确认原版目录当前两个 8.x 包均含相同五个根文件，8.1.28 已从零下载并验证卸载。随包样例已纳入 BUNDLED_CONFIG 指纹保护，未单独实测用户修改样例分支。
- CPA4、6、7。管理链接在 YAML 缺失时仅读默认端口。配置和环境各保留脏稿，干净重进重读，冲突允许重载。模板改按需查询设置，初始化一次取值。语言切换后恢复、文件不变测试通过。cliproxy_post 复核以上修正。
- CPA1–2、4、7、10。首轮 19 对同态双语图和卸载确认未发现表格、按钮或长路径遮挡。英文 Homebrew 仍在加载，中文缺三张空态。中文深色 YAML 注释颜色由公共 NSH 高亮决定，与原版 Monaco 有差异。原版两条模拟安装、Homebrew 已装，原生窗口真实一条且 Homebrew 未装，日志为真实服务输出。
- 最终 22 组同态及中文卸载框复核通过。英文 Homebrew 显示 8.1.27 和未安装操作，中文重开三种空态一致，保留上述原生高亮差异。
