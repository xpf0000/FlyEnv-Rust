# GVM 管理器首次安装调查

固定原版 FlyEnv `c39c72dfa6bbfcd61c65fae29231b99460e8bc7c`。范围为 `golang.gvm-manager-bootstrap`。本记录待独立前审。已安装 GVM 的版本目录、安装、切换和卸载另有正式窗口证据。[现有 GVM 版本操作](../evidence/macos/go-gvm.md)

`src/render/components/GoLang/gvm/index.vue` 在判断未安装时展示安装提示。`setup.ts` 通过终端执行 `command.ts` 的 moovweb 安装器，完成后刷新 init 路径和版本列表。原版在 Unix 展示此入口。历史 `go-gvm-test.ts` 覆盖命令、标签和版本状态。首次管理器安装需要额外核实它怎样创建目录、写 shell profile，以及失败和重复请求的状态。[历史回归](go-projects-pre.md)

2026-12-12 获取原版使用的 `master/binscripts/gvm-installer`，与发布者提交 `dd652539fa4b771840846f8319fad303c7d0a8d2` 的同文件一致，SHA256 为 `45553fe3f3cff3f7766a79f3a2f4a962cf623c984d3b960574a9ab9524ad1905`。同次直接 Git 获取超时。下载官方提交的源码 tarball，解包后用临时 Git 索引重新生成源码树，精确等于发布者的树 `d2874adf8f6a34c25ba67d899594b71c8c2ffca6`。用一个仅供测试传输的本地快照提交作为 `SRC_REPO`，原安装器执行真正的 `git clone`、`checkout master` 和初始化。两次沙箱运行均关闭网络和临时目录外写入。[官方脚本](https://raw.githubusercontent.com/moovweb/gvm/dd652539fa4b771840846f8319fad303c7d0a8d2/binscripts/gvm-installer)

```sh
python3 tests/parity/verify-original-gvm-bootstrap.py \
  --installer INSTALLER \
  --sha256 45553fe3f3cff3f7766a79f3a2f4a962cf623c984d3b960574a9ab9524ad1905 \
  --tree d2874adf8f6a34c25ba67d899594b71c8c2ffca6 --repo-mirror VERIFIED_TREE_MIRROR
```

本机 macOS arm64、zsh 登录 shell，真实安装 GVM 1.0.22 两次。默认模式在临时 `.zshrc` 的原始内容后追加一条 `source`，其余三份初始化档逐字保留。`GVM_NO_UPDATE_PROFILE=1` 时四份都逐字保留。两次均创建有效 `scripts/gvm`，新 Bash 会话运行 `gvm version` 和 `gvm list` 成功。重复运行返回已安装提示并保留首次 init 文件。镜像、安装器副本和两个临时用户档用后清理。

Linux shell profile 分支、正常窗口确认、终端取消、失败后恢复和跨会话重新发现仍需实测。用户的真实 shell 档修改应由明确的界面决定延续哪种模式。
