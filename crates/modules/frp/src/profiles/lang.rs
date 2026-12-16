use flyenv_shared::Error;

#[derive(Clone, Copy)]
pub(crate) struct Lang(pub bool);

impl Lang {
    pub(crate) fn text(self, key: &'static str) -> &'static str {
        let (en, zh) = match key {
            "remotePort" => ("Remote port", "远程端口"),
            "localPort" => ("Local port", "本地端口"),
            "portRange" => (
                "{label} must be between 1 and 65535.",
                "{label}必须是 1-65535",
            ),
            "nameRequired" => ("Enter a proxy name.", "代理名称不能为空"),
            "invalidName" => (
                "Proxy names may contain only letters, digits, underscores, dots and hyphens.",
                "代理名称只能包含字母、数字、下划线、点和中划线",
            ),
            "unknownType" => ("Unsupported proxy type: {type}", "不支持的代理类型：{type}"),
            "invalidIp" => ("Enter a valid local address.", "本地 IP 格式不正确"),
            "domainRequired" => (
                "Enter at least one domain for {type}.",
                "{type} 类型必须填写至少一个域名",
            ),
            "domainsUnsupported" => (
                "{type} does not support customDomains. Use HTTP or HTTPS for hostname routing.",
                "frp 的 {type} 类型不支持 customDomains，请改用 http 或 https",
            ),
            "invalidDomain" => ("Invalid domain: {domain}", "域名格式不正确：{domain}"),
            "certPair" => (
                "Provide both the certificate and the private key.",
                "证书 crt 与 key 必须同时填写",
            ),
            "certNeedsHttps" => (
                "Custom certificates require an HTTPS proxy.",
                "只有 https 类型支持自定义证书",
            ),
            "muxProtocol" => (
                "TCPMUX supports only the httpconnect multiplexer.",
                "tcpmux 目前只支持 httpconnect 复用协议",
            ),
            "configComment" => (
                "# frpc configuration (TOML). Saving changes restarts a running client.",
                "# frpc 配置（TOML）。修改后保存，服务运行中保存会自动重启。",
            ),
            "tokenComment" => (
                "# Use the same auth.token as the frps server.",
                "# 必须与 frps 的 auth.token 一致",
            ),
            "logComment" => (
                "# Disable ANSI colors in the log viewer.",
                "# 关闭 ANSI 颜色码，否则日志查看器会残留 1;34m / 0m 之类的转义片段",
            ),
            "emptyConfig" => (
                "The configuration file cannot be empty.",
                "配置文件不能为空",
            ),
            "conflict" => (
                "The file changed on disk. Reopen it before saving.",
                "配置已被修改，请重新打开配置文件",
            ),
            "profileChanged" => (
                "The startup profile changed. Refresh the proxy list.",
                "启动配置已切换，请刷新代理列表",
            ),
            "invalidProxy" => ("Invalid proxy settings.", "代理设置无效"),
            "invalidProxyName" => ("Invalid proxy name.", "代理名称无效"),
            "invalidProxyArray" => (
                "proxies must be a TOML array of tables.",
                "proxies 必须是 TOML 表数组",
            ),
            "customPlugin" => (
                "Edit custom plugin settings in the configuration file.",
                "请在配置文件中修改此代理的自定义插件设置",
            ),
            "proxyMissing" => ("Proxy not found.", "未找到该代理"),
            "duplicateProxies" => (
                "Fix duplicate proxy names in the configuration file.",
                "配置中有重名代理，请在配置文件修正",
            ),
            "proxyExists" => (
                "A proxy named “{name}” already exists.",
                "代理名称 “{name}” 已存在",
            ),
            "editInFile" => (
                "Edit this proxy in the configuration file.",
                "请在配置文件中编辑此代理",
            ),
            "changeTypeInFile" => (
                "This proxy has custom fields. Change its type in the configuration file.",
                "此代理包含自定义字段，请在配置文件中切换类型",
            ),
            "editTomlInFile" => (
                "Edit this TOML structure in the configuration file.",
                "请在配置文件中编辑此 TOML 结构",
            ),
            "unsupportedToml" => (
                "This proxy contains TOML the form cannot safely edit. Use the configuration file.",
                "此代理包含无法安全编辑的 TOML 结构，请直接修改配置文件",
            ),
            "invalidProfileState" => ("Invalid profile list state file.", "配置列表状态文件无效"),
            "fileMissing" => ("Configuration file not found.", "配置文件不存在"),
            "invalidFileName" => (
                "File names may contain only letters, digits, underscores, dots and hyphens.",
                "文件名只能包含字母、数字、下划线、点和中划线",
            ),
            "profileExists" => (
                "A profile named “{name}” already exists.",
                "配置 “{name}” 已存在",
            ),
            "noteWriteFailed" => (
                "The profile was created, but the note could not be saved. Refresh the list.",
                "配置文件已创建，但备注保存失败，请刷新列表",
            ),
            "lastProfile" => (
                "Keep at least one configuration file.",
                "至少保留一个配置文件",
            ),
            "deleteFailed" => (
                "Could not delete the profile. Refresh the list to check the startup profile and notes.",
                "配置删除失败，启动配置或备注可能已变更，请刷新列表",
            ),
            _ => return key,
        };
        if self.0 { zh } else { en }
    }
    pub(crate) fn error(self, key: &'static str) -> Error {
        Error::new(key, self.text(key))
    }
    pub(crate) fn with(self, key: &'static str, field: &str, value: &str) -> Error {
        Error::new(key, self.text(key).replace(field, value))
    }
}
