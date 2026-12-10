# 已登记项目的 package.json 抽屉

正常 App.tsx 使用新数据根、新项目目录，经 Node.js Projects 的 Add Project 保存后，从实际项目行打开原生右侧抽屉。macOS arm64、NSH 0.8.1。受测 package.json 含两个有序脚本、一个带 scope 的依赖以及一个开发依赖。[实机画面](node-package.png)

```sh
export PATH="$HOME/.cargo/bin:$PATH"
python3 tests/ui/verify-node-package.py --screenshots-dir /tmp/flyenv-node-package-images
cargo test --locked -p flyenv-application --test node_projects
```

第一条退出 0。点击脚本命令复制，系统 pbpaste 读到 node fixtures/check.js；核验项目文档没有被更改。随后把临时文件改坏、移走、放回，每次用抽屉内的刷新确认错误、缺失和恢复，并检查旧脚本按钮不再存在。第二条 4/4 通过，其中包含两个 AppContext 的目录租约、过期 revision、坏 JSON、缺失 ID、依赖分组及项目外的符号链接。真实 macOS 后台窗口采用进程内绘制。npm/yarn/pnpm 运行脚本及依赖更新属于后续动作。
