# MkCert macOS 主清单

原版 c39c72dfa6bbfcd61c65fae29231b99460e8bc7c。src/render/components/MkCert/{Module.ts,aside.vue,Index.vue,Certs.vue,MkCertStore.ts}，src/render/util/Host.ts，src/fork/module/MkCert/{index,batch}.ts。

- MKC1 site，顺序 23，sslmake，非服务及托盘。按 Index.vue 只给 Service、Version Manager、Certificates 三段，首屏 checkVersion。Setup.vue 无该入口。证书卡头 30，版本小号 w-52、CAROOT 路径和 Finder、Install CA、Generate all，站点卡、证书和私钥路径及 reveal、单站点重签、XTerm、结果摘要和取消／确认。
- MKC2 自定义目录、旧 app、系统与管理器路径发现 mkcert。--version 取 v 后 2–5 数字段，失败保留行。当前版本按应用 PATH、系统 PATH、首项。原版下拉 bin 和实际命令所用 currentVersion 可能不同，结合实际交互核对。-CAROOT 路径不可跨版本串用。
- MKC3 macOS 开启 Homebrew 和 Static，无 Port，原版单文件 OneEnv 及 FiloSottile/mkcert/releases，按架构选择真实可验证资产，0755，取消和删除交给既有受管流程。无自行构建。
- MKC4 安装根证书只有用户明确点击后在可见 PTY 执行所选 mkcert -install。测试不改真实信任库。任务由模块持有，防重入、切页保留、重挂、终端可取消，结束确认才关闭。区分终端退出与真实信任成功。
- MKC5 be469ded 与 f98e9211 的批量签发覆盖所有站点，含未启用 SSL。域名为名称加别名去重排序。显式证书或私钥路径各自优先，缺项默认 CA/<id>/CA-<id>.crt 或 .key。冲突按 macOS 绝对路径忽略大小写，拒绝换行空值及空域。受控命令临时证书和私钥、-- 后域名、安全引号、成功标记、X509 密钥匹配、双文件提交失败回滚和临时回收。失败按行保留独立成功，取消后也处理已签项。
- MKC6 确认时按 id 检查站点和路径，已开启且双路径完整跳过，否则走已有 hosts 编辑启用 HTTPS，写失败逐行标记。沿用现有证书和文件权限边界，不替换既有 OpenSSL CA。原版 test/mkcert-batch.test.ts 四条断言需独立复跑，原生测试隔离 CAROOT。

采纳[交叉复核](../reviews/mkcert-pre.md)的六组补充。无当前版本的初次入口由 checkVersion 转版本管理，区别于无安装和无站点两个证书页状态。显式选取后按界面选中的同一个 bin 查询 CAROOT 和执行命令，原版只改显示的问题不保留。结果按站点 id 关联，签发和 HTTPS 启用分别记录。安装 CA 取消后关闭，生成取消后收尾待确认。预备及运行可取消，发布后等明确终态，退出回收专属 PTY 和暂存。MCP 有查询与安装，无服务生命周期。见[原版运行](../evidence/macos/original/mkcert/README.md)。
