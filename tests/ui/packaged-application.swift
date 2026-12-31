import AppKit
import ApplicationServices
import Foundation

func isPrivateFixture(_ directory: URL, prefix: String = "flyenv-release-nginx-") -> Bool {
    let parent = URL(fileURLWithPath: "/tmp", isDirectory: true).resolvingSymlinksInPath()
    return directory.deletingLastPathComponent().path == parent.path
        && directory.lastPathComponent.hasPrefix(prefix)
}

// File panels require the usual application activation through LaunchServices.
if CommandLine.arguments.count == 4 && CommandLine.arguments[1] == "--launch" {
    let bundle = URL(fileURLWithPath: CommandLine.arguments[2]).resolvingSymlinksInPath()
    let fixture = URL(fileURLWithPath: CommandLine.arguments[3]).resolvingSymlinksInPath()
    guard isPrivateFixture(fixture) || isPrivateFixture(fixture, prefix: "flyenv-release-site-tls-")
            || isPrivateFixture(fixture, prefix: "flyenv-release-mongodb-")
            || isPrivateFixture(fixture, prefix: "flyenv-release-rustfs-"),
          let id = Bundle(url: bundle)?.bundleIdentifier, id == "com.flyenv.native.poc"
    else { exit(2) }
    let existing = Set(NSRunningApplication.runningApplications(withBundleIdentifier: id).map(\.processIdentifier))
    let user = fixture.appendingPathComponent("user").path
    let launch = NSWorkspace.OpenConfiguration()
    launch.activates = true
    launch.createsNewApplicationInstance = true
    launch.arguments = ["-ApplePersistenceIgnoreState", "YES"]
    launch.environment = [
        "HOME": user, "CFFIXED_USER_HOME": user,
        "FLYENV_POC_HOME": fixture.appendingPathComponent("app").path,
        "FLYENV_DATA_ROOT": fixture.appendingPathComponent("legacy").path,
        "XDG_CONFIG_HOME": fixture.appendingPathComponent("user/config").path,
        "LANG": "en_US.UTF-8", "LC_ALL": "en_US.UTF-8",
        "PATH": ProcessInfo.processInfo.environment["PATH"] ?? "/usr/bin:/bin",
    ]
    NSWorkspace.shared.openApplication(at: bundle, configuration: launch) { instance, error in
        guard let instance, instance.bundleIdentifier == id,
              instance.bundleURL?.resolvingSymlinksInPath() == bundle,
              !existing.contains(instance.processIdentifier)
        else {
            fputs("LaunchServices did not return a new private test instance: \(String(describing: error))\n", stderr)
            exit(9)
        }
        print(instance.processIdentifier)
        exit(0)
    }
    RunLoop.main.run(until: Date().addingTimeInterval(12))
    exit(9)
}

guard CommandLine.arguments.count == 5,
      let pid = Int32(CommandLine.arguments[1]) else { exit(2) }
let qdrantFixture: URL? = {
    guard CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host" else { return nil }
    let file = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
    let base = file.deletingLastPathComponent()
    // Only allow the exact, generated documents under the runtime panel
    // fixture. Never navigate to a real installation.
    let runtimeFiles = [
        "server/consul/consul-2.json", "server/consul/consul.log",
        "server/etcd/etcd.yaml", "server/etcd/etcd-3.7.1-start-out.log",
        "server/etcd/etcd-3.7.1-start-error.log", "server/rnacos/rnacos.env",
        "server/rnacos/rnacos-0.8.6-start-out.log", "server/rnacos/rnacos-0.8.6-start-error.log",
        "server/temporal/config/temporal-v1.31.2.yaml", "server/temporal/config/temporal-ui.yaml",
        "server/temporal/temporal-1.31.2-start-out.log", "server/temporal/temporal-1.31.2-start-error.log",
        "server/temporal/temporal-ui-start-out.log", "server/temporal/temporal-ui-start-error.log",
        "server/temporal-cli/temporal-cli-v1.8.1.conf", "server/temporal-cli/temporal-cli-1.8.1-start-out.log",
        "server/meilisearch/meilisearch.toml", "server/typesense/typesense-server.ini",
        "server/zincsearch/zincsearch.env", "app/elasticsearch/v9.4.4/config/elasticsearch.yml",
        "app/opensearch/2.19.0/config/opensearch.yml",
    ]
    let reveal = CommandLine.arguments[3] == "verify-finder-selection"
    if reveal || ["verify-site-save-folder", "export-private-config"].contains(CommandLine.arguments[3]) {
        for relative in runtimeFiles {
            var root = reveal ? file : file.appendingPathComponent("document")
            for _ in ("legacy/" + relative).split(separator: "/") { root.deleteLastPathComponent() }
            guard isPrivateFixture(root, prefix: "flyenv-runtime-files-") else { continue }
            let doc = root.appendingPathComponent("legacy/" + relative)
            if (reveal ? doc : doc.deletingLastPathComponent()).path == file.path,
               (try? doc.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true {
                return root
            }
        }
    }
    switch CommandLine.arguments[3] {
    case "import-private-config" where file.lastPathComponent == "Nginx-Input.conf",
         "export-private-config" where file.lastPathComponent == "Nginx-Export":
        return isPrivateFixture(base, prefix: "flyenv-nginx-panel-") ? base : nil
    case "import-private-config" where file.lastPathComponent == "Legacy.conf":
        return isPrivateFixture(base, prefix: "flyenv-apache-delta-") ? base : nil
    case "export-private-config" where file.lastPathComponent == "Apache-Export":
        return isPrivateFixture(base, prefix: "flyenv-apache-delta-") ? base : nil
    case "choose-search-ca" where file.lastPathComponent == "Runtime-CA":
        return isPrivateFixture(base, prefix: "flyenv-runtime-files-") ? base : nil
    case "verify-site-open-folder" where file.lastPathComponent == "Runtime-Input.ini",
         "import-private-config" where file.lastPathComponent == "Runtime-Input.ini":
        return isPrivateFixture(base, prefix: "flyenv-runtime-files-") ? base : nil
    case "verify-site-save-folder" where isPrivateFixture(base, prefix: "flyenv-runtime-files-"),
         "export-private-config" where isPrivateFixture(base, prefix: "flyenv-runtime-files-"):
        guard ["Runtime-Export", "Runtime-Project"].contains(file.lastPathComponent)
                || file.lastPathComponent.hasPrefix("flyenv-profile-") else { return nil }
        return base
    case "runtime-overwrite-Cancel", "runtime-overwrite-Replace":
        let root = base.deletingLastPathComponent()
        guard isPrivateFixture(root, prefix: "flyenv-runtime-files-"),
              base.lastPathComponent == "Runtime-Export",
              ["apache-custom.ini", "apache-custom.ps1", "apache-custom.conf", "apache-custom.yml", "apache-custom.yaml", "apache-custom.env"].contains(file.lastPathComponent),
              (try? file.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true else { return nil }
        return root
    case "cancel-open-panel", "cancel-save-panel":
        if isPrivateFixture(file, prefix: "flyenv-runtime-files-") { return file }
        return isPrivateFixture(file, prefix: "flyenv-apache-delta-") || isPrivateFixture(file, prefix: "flyenv-nginx-panel-") ? file : nil
    case "import-private-config" where file.lastPathComponent == "Input.yaml",
         "export-private-config" where file.lastPathComponent == "Qdrant-Export":
        return isPrivateFixture(base, prefix: "qd-delta-") ? base : nil
    case "verify-finder-selection":
        if file.lastPathComponent == "project.ini" && base.lastPathComponent == "Runtime-Project"
           && isPrivateFixture(base.deletingLastPathComponent(), prefix: "flyenv-runtime-files-") {
            return base.deletingLastPathComponent()
        }
        let root = base.deletingLastPathComponent().deletingLastPathComponent()
        guard isPrivateFixture(root, prefix: "qd-delta-"),
              ["old copy/config/config.yaml", "app/qdrant/qdrant-1.18.3-start-out.log"]
                .contains(where: { root.appendingPathComponent($0).path == file.path }) else { return nil }
        return root
    default: return nil
    }
}()
let postgresPicker = CommandLine.arguments[3] == "choose-private-folder"
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && isPrivateFixture(URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        .deletingLastPathComponent(), prefix: "flyenv-postgresql-goal-")
let runtimeFolderPicker = CommandLine.arguments[3] == "choose-private-folder"
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && isPrivateFixture(URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        .deletingLastPathComponent(), prefix: "flyenv-runtime-files-")
let flutterPicker = CommandLine.arguments[3] == "choose-private-folder"
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && isPrivateFixture(URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        .deletingLastPathComponent(), prefix: "flyenv-flutter-")
let phpProjectPicker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host" && {
    let requested = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
    switch CommandLine.arguments[3] {
    case "choose-private-folder":
        return requested.lastPathComponent == "FlyEnv-Positive-PHP Project"
            && isPrivateFixture(requested.deletingLastPathComponent(), prefix: "flyenv-php-project-picker-")
    case "cancel-folder-panel":
        return isPrivateFixture(requested, prefix: "flyenv-php-project-picker-")
    default:
        return false
    }
}()
let invalidInstallFinder = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && CommandLine.arguments[3] == "watch-finder-installation"
    && ["flyenv-php-invalid-", "flyenv-search-issues-"].contains { prefix in
        isPrivateFixture(URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
            .deletingLastPathComponent(), prefix: prefix)
    }
let runtimeClassicTray = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && CommandLine.arguments[3] == "choose-classic-tray-command"
    && isPrivateFixture(URL(fileURLWithPath: CommandLine.arguments[0]).resolvingSymlinksInPath()
        .deletingLastPathComponent(), prefix: "flyenv-runtime-tray-")
    && ["NodeJS", "Go", "Java", "Python", "Bun", "Deno", "Erlang", "Ruby", "Perl", ".NET",
        "Swoole CLI", "RoadRunner", "Rust", "Zig", "Flutter"].contains(CommandLine.arguments[4])
let phpClassicTray = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && CommandLine.arguments[3] == "choose-classic-tray-command"
    && CommandLine.arguments[4] == "PHP"
let llamaPicker = ["choose-private-folder", "import-private-config"].contains(CommandLine.arguments[3])
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && isPrivateFixture(URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        .deletingLastPathComponent(), prefix: "flyenv-llama-legacy-window-")
let legacyPreferencesPicker = CommandLine.arguments[3] == "import-private-legacy-preferences"
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let source = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let profile = source.deletingLastPathComponent()
        return source.lastPathComponent == "user.json" && profile.lastPathComponent == "original-profile"
            && isPrivateFixture(profile.deletingLastPathComponent(), prefix: "flyenv-legacy-preferences-")
    }()
let legacyVersionsPicker = CommandLine.arguments[3] == "import-private-legacy-versions"
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let source = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let profile = source.deletingLastPathComponent()
        return ["user.json", "flyenv-installed-version-notes.json"].contains(source.lastPathComponent)
            && profile.lastPathComponent == "original-profile"
            && isPrivateFixture(profile.deletingLastPathComponent(), prefix: "flyenv-legacy-versions-")
    }()
let legacySitesPicker = ["import-private-legacy-sites", "cancel-open-panel", "verify-site-open-folder"].contains(CommandLine.arguments[3])
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let source = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        return source.lastPathComponent == "generated-host-plain.json"
            && isPrivateFixture(source.deletingLastPathComponent(), prefix: "flyenv-legacy-sites-import-")
    }()
let sitePathPicker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host" && {
    let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
    guard isPrivateFixture(target.deletingLastPathComponent(), prefix: "flyenv-host-row-") else { return false }
    switch CommandLine.arguments[3] {
    case "choose-private-folder", "cancel-folder-panel":
        return target.lastPathComponent == "FlyEnv-Positive-Root"
    case "import-site-tls-file", "cancel-open-panel":
        return ["public.crt", "private.key"].contains(target.lastPathComponent)
    default: return false
    }
}()
let siteFinder = ["verify-site-reveal", "press-vhost-backdrop"].contains(CommandLine.arguments[3])
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let parent = target.deletingLastPathComponent()
        if target.lastPathComponent == "web" {
            return isPrivateFixture(parent, prefix: "flyenv-host-row-")
        }
        if target.lastPathComponent == "101.conf" {
            if ["nginx", "apache", "caddy", "frankenphp"].contains(parent.lastPathComponent) {
                let root = (0..<4).reduce(parent) { dir, _ in dir.deletingLastPathComponent() }
                return isPrivateFixture(root, prefix: "flyenv-host-row-")
                    && target.path == root.appendingPathComponent("app/hosts/vhost/\(parent.lastPathComponent)/101.conf").path
            }
            let root = (0..<5).reduce(parent) { dir, _ in dir.deletingLastPathComponent() }
            return isPrivateFixture(root, prefix: "flyenv-host-row-")
                && target.path == root.appendingPathComponent("app/hosts/vhost/managed/rewrite/101.conf").path
        }
        return target.lastPathComponent == "app.hosts.txt" && parent.lastPathComponent == "app"
            && isPrivateFixture(parent.deletingLastPathComponent(), prefix: "flyenv-host-row-")
    }()
let siteBackupPicker = ["export-private-sites", "cancel-save-panel", "verify-site-save-folder"].contains(CommandLine.arguments[3])
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let folder = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        return folder.lastPathComponent == "Host-Export"
            && isPrivateFixture(folder.deletingLastPathComponent(), prefix: "flyenv-legacy-sites-import-")
    }()
let legacyToolsPicker = CommandLine.arguments[3] == "import-private-legacy-tools"
    && CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let source = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        return source.lastPathComponent == "app.tools.json"
            && isPrivateFixture(source.deletingLastPathComponent(), prefix: "flyenv-legacy-tools-window-")
    }()
let qrPicker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let parent = target.deletingLastPathComponent()
        switch CommandLine.arguments[3] {
        case "export-qr", "export-qr-new", "export-qr-Cancel", "export-qr-Replace", "verify-site-save-folder":
            return ["QR-Export", "data"].contains(target.lastPathComponent)
                && isPrivateFixture(parent, prefix: "flyenv-qr-")
        case "verify-qr-reveal":
            return target.lastPathComponent == "qr-code.png" && parent.lastPathComponent == "QR-Export"
                && isPrivateFixture(parent.deletingLastPathComponent(), prefix: "flyenv-qr-")
        case "cancel-save-panel", "press-site-qr":
            return isPrivateFixture(target, prefix: "flyenv-qr-")
        default:
            return false
        }
    }()
let base64Picker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let parent = target.deletingLastPathComponent()
        switch CommandLine.arguments[3] {
        case "import-base64":
            return target.lastPathComponent == "FlyEnv-Input.bin" && isPrivateFixture(parent, prefix: "flyenv-base64-")
        case "export-base64", "export-base64-Cancel", "export-base64-Replace":
            return ["Binary-Export", "data"].contains(target.lastPathComponent)
                && isPrivateFixture(parent, prefix: "flyenv-base64-")
        case "verify-base64-reveal":
            return target.lastPathComponent == "base64.bin" && parent.lastPathComponent == "Binary-Export"
                && isPrivateFixture(parent.deletingLastPathComponent(), prefix: "flyenv-base64-")
        case "cancel-save-panel", "cancel-open-panel":
            return isPrivateFixture(target, prefix: "flyenv-base64-")
        default:
            return false
        }
    }()
let jsonConverterPicker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        switch CommandLine.arguments[3] {
        case "import-private-json-converter":
            return ["FlyEnv-Input.json", "FlyEnv-Empty.json"].contains(target.lastPathComponent)
                && isPrivateFixture(target.deletingLastPathComponent(), prefix: "flyenv-json-converter-")
        case "export-private-json-converter":
            return target.lastPathComponent == "FlyEnv-Json-Export"
                && isPrivateFixture(target.deletingLastPathComponent(), prefix: "flyenv-json-converter-")
        case "verify-json-converter-reveal":
            let folder = target.deletingLastPathComponent()
            return target.lastPathComponent == "json-converter.json" && folder.lastPathComponent == "FlyEnv-Json-Export"
                && isPrivateFixture(folder.deletingLastPathComponent(), prefix: "flyenv-json-converter-")
        case "cancel-open-panel", "cancel-save-panel":
            return isPrivateFixture(target, prefix: "flyenv-json-converter-")
        default:
            return false
        }
    }()
let sslPicker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let root = target.deletingLastPathComponent()
        switch CommandLine.arguments[3] {
        case "import-private-ca", "verify-ca-reveal":
            return target.lastPathComponent == "Development CA.crt" && root.lastPathComponent == "SSL Demo"
                && isPrivateFixture(root.deletingLastPathComponent(), prefix: "flyenv-ssl-")
        case "choose-private-folder":
            return target.lastPathComponent == "FlyEnv-Positive-Leaf" && isPrivateFixture(root, prefix: "flyenv-ssl-")
        case "cancel-open-panel":
            return isPrivateFixture(target, prefix: "flyenv-ssl-")
        default:
            return false
        }
    }()
let imagePicker = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && {
        let target = URL(fileURLWithPath: CommandLine.arguments[4]).resolvingSymlinksInPath()
        let root = target.deletingLastPathComponent()
        switch CommandLine.arguments[3] {
        case "import-private-image":
            return target.lastPathComponent == "FlyEnv-Input.png" && isPrivateFixture(root, prefix: "flyenv-image-test-")
        case "choose-private-folder", "export-private-image":
            return ["FlyEnv-Positive-Output", "FlyEnv-Positive-Backup", "FlyEnv-Positive-Export"].contains(target.lastPathComponent)
                && isPrivateFixture(root, prefix: "flyenv-image-test-")
        case "cancel-open-panel", "cancel-save-panel":
            return isPrivateFixture(target, prefix: "flyenv-image-test-")
        default:
            return false
        }
    }()
let generalTrayHost = CommandLine.arguments[2] == "nsh-app-flyenv-native-macos-host"
    && ((CommandLine.arguments[3] == "inspect-general-tray" && ["classic", "classic-zh", "modern"].contains(CommandLine.arguments[4]))
        || (CommandLine.arguments[3] == "choose-classic-tray-command" && CommandLine.arguments[4] == "Show Main Window"))
    && NSRunningApplication(processIdentifier: pid)?.executableURL?.resolvingSymlinksInPath()
        == URL(fileURLWithPath: FileManager.default.currentDirectoryPath)
            .appendingPathComponent("target/debug/nsh-app-flyenv-native-macos-host").resolvingSymlinksInPath()
guard let application = NSRunningApplication(processIdentifier: pid),
      (qdrantFixture != nil || postgresPicker || flutterPicker || runtimeFolderPicker || phpProjectPicker || invalidInstallFinder || runtimeClassicTray || phpClassicTray || generalTrayHost || llamaPicker || legacyPreferencesPicker || legacyVersionsPicker || legacySitesPicker || siteBackupPicker || sitePathPicker || siteFinder || legacyToolsPicker || base64Picker || jsonConverterPicker || imagePicker || sslPicker || qrPicker)
                    ? application.executableURL?.lastPathComponent == CommandLine.arguments[2]
                    : application.bundleIdentifier == CommandLine.arguments[2] else {
    fputs("The expected private packaged application was unavailable for PID \(pid).\n", stderr)
    exit(2)
}
guard AXIsProcessTrusted() else {
    fputs("macOS Accessibility permission is required for packaged window verification.\n", stderr)
    exit(3)
}

let action = CommandLine.arguments[3]
let identifier = CommandLine.arguments[4]
let app = AXUIElementCreateApplication(pid)
AXUIElementSetMessagingTimeout(app, 0.7)

func attribute(_ element: AXUIElement, _ name: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, name as CFString, &value) == .success else { return nil }
    return value
}

func findElement(in candidates: [AXUIElement], children: [String] = ["AXChildren", "AXSheets"],
                 matching: (AXUIElement) -> Bool) -> AXUIElement? {
    var pending = candidates
    var visited = Set<AXUIElement>()
    while let node = pending.popLast() {
        guard visited.insert(node).inserted else { continue }
        if matching(node) { return node }
        for name in children {
            pending.append(contentsOf: ((attribute(node, name) as? [AXUIElement]) ?? []).reversed())
        }
    }
    return nil
}

func findControl() -> AXUIElement? {
    let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    let children = identifier.hasPrefix("open-installation-")
        ? ["AXChildren", "AXSheets", "AXContents", "AXRows", "AXVisibleChildren"] : ["AXChildren", "AXSheets"]
    return findElement(in: windows, children: children) { node in
        if attribute(node, "AXIdentifier") as? String == identifier { return true }
        if action == "wait-label" { return matchesLabel(node, identifier) }
        if ["press-combo", "end-language-menu"].contains(action), attribute(node, "AXRole") as? String == "AXComboBox" {
            return matchesLabel(node, identifier)
        }
        if action == "press-choice", attribute(node, "AXRole") as? String == "AXStaticText",
           matchesLabel(node, identifier) {
            var actions: CFArray?
            return AXUIElementCopyActionNames(node, &actions) == .success
                && (actions as? [String])?.contains("AXPress") == true
        }
        if action == "press-label", attribute(node, "AXRole") as? String == "AXButton" {
            return matchesLabel(node, identifier)
        }
        return action == "press-title"
            && attribute(node, "AXRole") as? String == "AXButton"
            && attribute(node, "AXTitle") as? String == identifier
    }
}

func watchFinderInstallation() -> Int32 {
    let folder = URL(fileURLWithPath: identifier, isDirectory: true).resolvingSymlinksInPath()
    let fixture = folder.deletingLastPathComponent()
    guard (isPrivateFixture(fixture) || invalidInstallFinder),
          folder.lastPathComponent == "FlyEnv-Positive-replacement-" + fixture.lastPathComponent,
          let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first
    else { return 6 }
    let finderApp = AXUIElementCreateApplication(finder.processIdentifier)
    AXUIElementSetMessagingTimeout(finderApp, 0.6)
    let marker = "FlyEnv-Finder-Witness-" + fixture.lastPathComponent
    func matchesFolder(_ window: AXUIElement) -> Bool {
        ["AXDocument", "AXURL"].contains { fileURL(window, $0) == folder }
            || matchesLabel(window, folder.lastPathComponent)
            || findElement(in: [window], children: ["AXChildren", "AXContents", "AXRows", "AXVisibleChildren"]) {
                matchesLabel($0, marker)
            } != nil
    }
    let previous = Set(attribute(finderApp, "AXWindows") as? [AXUIElement] ?? [])
    guard !previous.contains(where: matchesFolder) else { return 7 }
    print("Ready to observe Finder")
    fflush(stdout)
    let deadline = Date().addingTimeInterval(20)
    while Date() < deadline && !application.isTerminated {
        let windows = attribute(finderApp, "AXWindows") as? [AXUIElement] ?? []
        if let window = windows.first(where: matchesFolder) {
            print("Finder opened the exact private installation directory")
            if !previous.contains(window), let button = attribute(window, "AXCloseButton"),
               CFGetTypeID(button) == AXUIElementGetTypeID(),
               AXUIElementPerformAction(unsafeBitCast(button, to: AXUIElement.self), "AXPress" as CFString) == .success {
                print("Closed the new private installation window")
            }
            return 0
        }
        Thread.sleep(forTimeInterval: 0.15)
    }
    fputs("Finder did not expose the newly opened private installation folder.\n", stderr)
    return 8
}

func matchesLabel(_ node: AXUIElement, _ expected: String) -> Bool {
    ["AXTitle", "AXDescription", "AXLabel", "AXValue"].contains {
        attribute(node, $0) as? String == expected
    }
}

func clickVisibleChoice() -> Int32 {
    func frontmost() -> Bool { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }
    if !frontmost() { _ = application.activate(options: []) }
    var option: AXUIElement?
    guard waitFor({
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        option = findElement(in: windows, children: ["AXChildren", "AXSheets", "AXContents", "AXVisibleChildren"]) {
            attribute($0, "AXRole") as? String == "AXStaticText" && matchesLabel($0, identifier)
        }
        return option != nil && frontmost()
    }), let option, let position = attribute(option, "AXPosition"), let extent = attribute(option, "AXSize"),
        CFGetTypeID(position) == AXValueGetTypeID(), CFGetTypeID(extent) == AXValueGetTypeID(),
        CGPreflightPostEventAccess() else { return 6 }
    var origin = CGPoint.zero
    var size = CGSize.zero
    guard AXValueGetValue(unsafeBitCast(position, to: AXValue.self), .cgPoint, &origin),
          AXValueGetValue(unsafeBitCast(extent, to: AXValue.self), .cgSize, &size),
          size.width > 0, size.height > 0 else { return 7 }
    let point = CGPoint(x: origin.x + size.width / 2, y: origin.y + size.height / 2)
    var hit: AXUIElement?
    var hitPID: pid_t = 0
    guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(), Float(point.x), Float(point.y), &hit) == .success,
          let hit, AXUIElementGetPid(hit, &hitPID) == .success, hitPID == pid, frontmost(),
          let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown, mouseCursorPosition: point, mouseButton: .left),
          let up = CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp, mouseCursorPosition: point, mouseButton: .left)
    else { return 8 }
    let before = CGEvent(source: nil)?.location
    down.post(tap: .cghidEventTap)
    up.post(tap: .cghidEventTap)
    if frontmost(), let before, let current = CGEvent(source: nil)?.location,
       abs(current.x - point.x) < 2 && abs(current.y - point.y) < 2 {
        CGWarpMouseCursorPosition(before)
    }
    return 0
}

func filePanel(accepting titles: [String]) -> AXUIElement? {
    let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    return findElement(in: windows) { node in
        let role = attribute(node, "AXRole") as? String
        let subrole = attribute(node, "AXSubrole") as? String
        guard role == "AXSheet" || subrole == "AXDialog" || subrole == "AXSystemDialog" else { return false }
        return findElement(in: [node]) {
            attribute($0, "AXRole") as? String == "AXButton"
                && titles.contains(attribute($0, "AXTitle") as? String ?? "")
        } != nil
    }
}

func cancelButton(in panel: AXUIElement) -> AXUIElement? {
    return findElement(in: [panel]) {
        attribute($0, "AXRole") as? String == "AXButton"
            && attribute($0, "AXTitle") as? String == "Cancel"
    }
}

func waitFor(_ condition: () -> Bool) -> Bool {
    let deadline = Date().addingTimeInterval(6)
    while Date() < deadline && !application.isTerminated {
        if condition() { return true }
        Thread.sleep(forTimeInterval: 0.08)
    }
    return false
}

func postKeyToPrivateWindow(_ code: CGKeyCode, flags: CGEventFlags = [], text: String? = nil) -> Bool {
    guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid,
          CGPreflightPostEventAccess(),
          let down = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: true),
          let up = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: false)
    else { return false }
    down.flags = flags
    up.flags = flags
    if let text {
        let units = Array(text.utf16)
        units.withUnsafeBufferPointer {
            down.keyboardSetUnicodeString(stringLength: $0.count, unicodeString: $0.baseAddress)
        }
    }
    down.post(tap: .cghidEventTap)
    up.post(tap: .cghidEventTap)
    return true
}

func typeNewSiteAlias() -> Int32 {
    guard identifier.range(of: #"^[a-z]+(?:-[a-z]+)*\.test$"#, options: .regularExpression) != nil else { return 6 }
    var input: AXUIElement?
    guard waitFor({
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        input = findElement(in: windows, children: ["AXChildren", "AXSheets", "AXContents", "AXVisibleChildren"]) {
            attribute($0, "AXIdentifier") as? String == "site-alias"
                || (attribute($0, "AXRole") as? String == "AXTextField" && matchesLabel($0, "Aliases"))
        }
        return input != nil && NSWorkspace.shared.frontmostApplication?.processIdentifier == pid
    }), let input, (attribute(input, "AXValue") as? String ?? "").isEmpty else { return 6 }
    func focused() -> Bool {
        if attribute(input, "AXFocused") as? Bool == true { return true }
        guard let focused = attribute(app, "AXFocusedUIElement"), CFGetTypeID(focused) == AXUIElementGetTypeID()
        else { return false }
        let field = unsafeBitCast(focused, to: AXUIElement.self)
        return CFEqual(field, input) || (attribute(field, "AXRole") as? String == "AXTextField" && matchesLabel(field, "Aliases"))
    }
    let focus = AXUIElementSetAttributeValue(input, "AXFocused" as CFString, kCFBooleanTrue)
    guard focus == .success, waitFor(focused) else {
        fputs("The private Aliases input did not take keyboard focus (\(focus.rawValue)).\n", stderr)
        return 7
    }
    guard postKeyToPrivateWindow(0, text: identifier),
          waitFor({ attribute(input, "AXValue") as? String == identifier }) else { return 8 }
    return 0
}

func navigatePanel(to requested: URL, accepting titles: [String]) -> Int32 {
    guard waitFor({ filePanel(accepting: titles) != nil }) else { return 10 }
    let previousFocus = attribute(app, "AXFocusedUIElement")
    guard postKeyToPrivateWindow(5, flags: [.maskCommand, .maskShift]) else { return 10 }

    var input: AXUIElement?
    let isFocusedInput: (AXUIElement) -> Bool = { node in
        ["AXTextField", "AXComboBox"].contains(attribute(node, "AXRole") as? String ?? "")
            && attribute(node, "AXSubrole") as? String != "AXSearchField"
            && (previousFocus.map { !CFEqual(node, $0) } ?? true)
            && attribute(node, "AXFocused") as? Bool == true
    }
    guard waitFor({
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        input = findElement(in: windows, matching: isFocusedInput)
        if input == nil, let focused = attribute(app, "AXFocusedUIElement"),
           CFGetTypeID(focused) == AXUIElementGetTypeID() {
            let element = unsafeBitCast(focused, to: AXUIElement.self)
            if isFocusedInput(element) { input = element }
        }
        return input != nil
    }), let input else { return 11 }

    let change = AXUIElementSetAttributeValue(input, "AXValue" as CFString, requested.path as CFString)
    if change != .success || attribute(input, "AXValue") as? String != requested.path {
        guard postKeyToPrivateWindow(0, flags: .maskCommand),
              postKeyToPrivateWindow(0, text: requested.path) else { return 12 }
    }
    guard waitFor({ attribute(input, "AXValue") as? String == requested.path }) else { return 12 }
    Thread.sleep(forTimeInterval: 0.4)
    guard postKeyToPrivateWindow(36) else { return 12 }
    return 0
}

func confirmPanel(accepting titles: [String], matching destination: (AXUIElement) -> Bool) -> Bool {
    var confirm: AXUIElement?
    let ready = waitFor {
        guard let panel = filePanel(accepting: titles), destination(panel) else { return false }
        confirm = findElement(in: [panel]) {
            attribute($0, "AXRole") as? String == "AXButton"
                && titles.contains(attribute($0, "AXTitle") as? String ?? "")
                && attribute($0, "AXEnabled") as? Bool == true
        }
        return confirm != nil
    }
    guard ready, let confirm else { return false }
    if action == "import-private-config", let root = qdrantFixture,
       root.lastPathComponent.hasPrefix("flyenv-apache-delta-") {
        // Signal the attached dialog responder only once the exact input was located.
        guard FileManager.default.createFile(atPath: root.appendingPathComponent("panel-ready").path,
                                             contents: Data()) else { return false }
        Thread.sleep(forTimeInterval: 5)
        guard NSWorkspace.shared.frontmostApplication?.processIdentifier == pid else { return false }
    }
    return AXUIElementPerformAction(confirm, "AXPress" as CFString) == .success
}

func choosePrivateFolder() -> Int32 {
    let requested = URL(fileURLWithPath: identifier).resolvingSymlinksInPath()
    let fixture = requested.deletingLastPathComponent()
    guard postgresPicker || flutterPicker || runtimeFolderPicker || phpProjectPicker || llamaPicker || sslPicker || imagePicker || sitePathPicker || isPrivateFixture(fixture) || isPrivateFixture(fixture, prefix: "flyenv-release-rustfs-"),
          requested.lastPathComponent.hasPrefix("FlyEnv-Positive-"),
          (try? requested.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
    else { return 6 }
    if runtimeFolderPicker { focusPrivatePanel(["Open", "Choose", "Select"]) }
    if postgresPicker || flutterPicker || runtimeFolderPicker || phpProjectPicker || llamaPicker || sslPicker || imagePicker || sitePathPicker {
        _ = application.activate(options: [])
        guard waitFor({ NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }) else { return 18 }
    }
    let titles = ["Open", "Choose", "Select"] + (postgresPicker || flutterPicker ? ["打开", "选取", "选择"] : [])
    let navigation = navigatePanel(to: requested, accepting: titles)
    guard navigation == 0 else { return navigation }
    guard confirmPanel(accepting: titles, matching: { panel in
        guard findElement(in: [panel], matching: { matchesLabel($0, requested.lastPathComponent) }) != nil else { return false }
        if runtimeFolderPicker && requested.lastPathComponent.hasPrefix("FlyEnv-Positive-Search") {
            return hasRuntimeWitness(panel, named: ".runtime-search-directory")
        }
        return true
    }) else { return 13 }
    print("Confirmed the exact private directory using the native AppKit chooser")
    return 0
}

func fileURL(_ node: AXUIElement, _ name: String) -> URL? {
    let value = attribute(node, name)
    let url = (value as? URL) ?? (value as? String).flatMap { URL(string: $0) }
    guard let url, url.isFileURL else { return nil }
    return url.resolvingSymlinksInPath()
}

func fileSelected(_ file: URL, in window: AXUIElement,
                  children: [String] = ["AXChildren", "AXSheets"]) -> Bool {
    // Finder may hide the PNG suffix. The QR fixture has exactly one file with this stem.
    func matchesName(_ node: AXUIElement) -> Bool {
        matchesLabel(node, file.lastPathComponent)
            || ((qrPicker || base64Picker) && matchesLabel(node, file.deletingPathExtension().lastPathComponent))
    }
    func matchesFile(_ node: AXUIElement) -> Bool {
        if let url = fileURL(node, "AXURL") { return url == file }
        return matchesName(node) || findElement(in: [node], matching: matchesName) != nil
    }
    return findElement(in: [window], children: children) { node in
        let role = attribute(node, "AXRole") as? String ?? ""
        if attribute(node, "AXSelected") as? Bool == true {
            if matchesName(node) {
                return fileURL(node, "AXURL").map { $0 == file } ?? true
            }
            if ["AXRow", "AXCell", "AXImage"].contains(role), matchesFile(node) { return true }
        }
        return ["AXSelectedChildren", "AXSelectedRows"].contains { name in
            (attribute(node, name) as? [AXUIElement])?.contains(where: matchesFile) == true
        }
    } != nil
}

func panelShowsFolder(_ panel: AXUIElement, _ folder: URL) -> Bool {
    findElement(in: [panel]) {
        attribute($0, "AXRole") as? String == "AXPopUpButton"
            && matchesLabel($0, folder.lastPathComponent)
    } != nil
}

// Observe the next sheet without navigating. Always cancel it, even if AppKit
// returned to a different directory.
func verifySiteFolder(open: Bool) -> Int32 {
    let input = URL(fileURLWithPath: identifier, isDirectory: !open).resolvingSymlinksInPath()
    let folder = open ? input.deletingLastPathComponent() : input
    var current: AXUIElement?
    guard waitFor({
        current = filePanel(accepting: open ? ["Open", "Choose", "Select"] : ["Save"])
        return current != nil
    }), let current, let cancel = cancelButton(in: current) else { return 22 }
    let retained = panelShowsFolder(current, folder)
    print(open ? "Next Open sheet retained" : "Next Save sheet retained", folder.lastPathComponent, retained)
    guard AXUIElementPerformAction(cancel, "AXPress" as CFString) == .success else { return 23 }
    return retained ? 0 : 24
}

func showInSavePanel(_ folder: URL) -> Int32 {
    let titles = ["Save"]
    var panel: AXUIElement?
    guard waitFor({
        panel = filePanel(accepting: titles)
        return panel != nil
    }), let panel else { return 10 }
    return panelShowsFolder(panel, folder) ? 0 : navigatePanel(to: folder, accepting: titles)
}

func confirmConfigExport(in folder: URL) -> Int32 {
    let titles = ["Save"]
    if !confirmPanel(accepting: titles, matching: { panelShowsFolder($0, folder) }) {
        if filePanel(accepting: ["Replace"]) != nil { return 0 }
        if let current = filePanel(accepting: titles) {
            let knownFolder = findElement(in: [current]) { matchesLabel($0, folder.lastPathComponent) } != nil
            let save = findElement(in: [current]) {
                attribute($0, "AXRole") as? String == "AXButton" && matchesLabel($0, "Save")
            }
            let enabled = save.flatMap { attribute($0, "AXEnabled") as? Bool }
            fputs("Save panel reached private folder: \(knownFolder), active Save button: \(String(describing: enabled)).\n", stderr)
        } else {
            fputs("The native Save panel was no longer visible after leaving Go to Folder.\n", stderr)
        }
        return 13
    }
    print("Confirmed the private destination in the native Save panel")
    return 0
}

// Activate only the verified development host after its own sheet is visible.
func focusPrivatePanel(_ titles: [String]) {
    guard runtimeFolderPicker || qdrantFixture?.lastPathComponent.hasPrefix("flyenv-apache-delta-") == true
          || qdrantFixture?.lastPathComponent.hasPrefix("flyenv-runtime-files-") == true,
          waitFor({ filePanel(accepting: titles) != nil }) else { return }
    let status = AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    print("Private panel activation", status.rawValue)
}

func exportPrivateConfig() -> Int32 {
    focusPrivatePanel(["Save"])
    let folder = URL(fileURLWithPath: identifier, isDirectory: true).resolvingSymlinksInPath()
    guard qdrantFixture != nil || (isPrivateFixture(folder.deletingLastPathComponent())
           && folder.lastPathComponent.hasPrefix("FlyEnv-Config-Export-")) || base64Picker || jsonConverterPicker || imagePicker || qrPicker || siteBackupPicker,
          (try? folder.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true
    else { return 6 }
    if qdrantFixture != nil || base64Picker || jsonConverterPicker || imagePicker || qrPicker || siteBackupPicker {
        _ = application.activate(options: [])
        guard waitFor({ NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }) else { return 18 }
    }
    let navigation = showInSavePanel(folder)
    guard navigation == 0 else { return navigation }
    if action == "export-to-new-private-folder" || action == "export-qr-new" {
        let created = folder.appendingPathComponent("FlyEnv-Created-Config", isDirectory: true)
        var savePanel: AXUIElement?
        guard !FileManager.default.fileExists(atPath: created.path), waitFor({
            savePanel = filePanel(accepting: ["Save"])
            return savePanel.map { panelShowsFolder($0, folder) } == true
        }), let savePanel else {
            fputs("The native Save panel did not show the private parent directory.\n", stderr)
            return 14
        }
        func newFolderButton() -> AXUIElement? {
            guard let current = filePanel(accepting: ["Save"]) else { return nil }
            return findElement(in: [current]) {
                attribute($0, "AXRole") as? String == "AXButton" && matchesLabel($0, "New Folder")
            }
        }
        if newFolderButton() == nil, let disclosure = findElement(in: [savePanel], matching: { node in
            attribute(node, "AXRole") as? String == "AXDisclosureTriangle"
                || ["Show Details", "Show More Options", "Expand"].contains(where: { matchesLabel(node, $0) })
        }) {
            guard AXUIElementPerformAction(disclosure, "AXPress" as CFString) == .success else { return 14 }
        }
        var newFolder: AXUIElement?
        guard waitFor({
            newFolder = newFolderButton()
            return newFolder != nil
        }), let newFolder else {
            fputs("The native Save panel did not expose its New Folder button.\n", stderr)
            return 14
        }
        // AppKit can enter the modal dialog before the first AXPress reply arrives.
        _ = AXUIElementPerformAction(newFolder, "AXPress" as CFString)
        var create: AXUIElement?
        var nameField: AXUIElement?
        guard waitFor({
            let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
            create = findElement(in: windows) {
                attribute($0, "AXRole") as? String == "AXButton" && matchesLabel($0, "Create")
            }
            guard create != nil, let focused = attribute(app, "AXFocusedUIElement"),
                  CFGetTypeID(focused) == AXUIElementGetTypeID() else { return false }
            let field = unsafeBitCast(focused, to: AXUIElement.self)
            guard attribute(field, "AXRole") as? String == "AXTextField" else { return false }
            nameField = field
            return true
        }), let create, let nameField else {
            fputs("The native New Folder dialog did not expose its Create button and name field.\n", stderr)
            return 15
        }
        let name = created.lastPathComponent
        guard postKeyToPrivateWindow(0, flags: .maskCommand), postKeyToPrivateWindow(0, text: name),
              waitFor({ attribute(nameField, "AXValue") as? String == name }) else { return 16 }
        _ = AXUIElementPerformAction(create, "AXPress" as CFString)
        guard waitFor({ (try? created.resourceValues(forKeys: [.isDirectoryKey]).isDirectory) == true })
        else { return 16 }
        let createdNavigation = showInSavePanel(created)
        guard createdNavigation == 0 else { return createdNavigation }
        print("Created the exact private directory using the native Save panel")
        return confirmConfigExport(in: created)
    }
    return confirmConfigExport(in: folder)
}

func decideConfigOverwrite() -> Int32 {
    let runtime = action.hasPrefix("runtime-overwrite-") && qdrantFixture != nil
    let identifier = runtime ? String(action.dropFirst("runtime-overwrite-".count))
        : base64Picker ? String(action.dropFirst("export-base64-".count))
        : qrPicker ? String(action.dropFirst("export-qr-".count)) : CommandLine.arguments[4]
    let filename = runtime ? URL(fileURLWithPath: CommandLine.arguments[4]).lastPathComponent
        : base64Picker ? "base64.bin" : qrPicker ? "qr-code.png" : "nginx-custom.conf"
    guard ["Cancel", "Replace"].contains(identifier) else { return 6 }
    let confirmed = waitFor {
        guard let panel = filePanel(accepting: ["Replace"]),
              findElement(in: [panel], matching: { node in
                  ["AXTitle", "AXValue", "AXDescription"].contains {
                      (attribute(node, $0) as? String)?.contains(filename) == true
                  }
              }) != nil,
              let replace = findElement(in: [panel], matching: {
                  attribute($0, "AXRole") as? String == "AXButton" && matchesLabel($0, "Replace")
              }), let parent = attribute(replace, "AXParent"),
              CFGetTypeID(parent) == AXUIElementGetTypeID()
        else { return false }
        let controls = unsafeBitCast(parent, to: AXUIElement.self)
        let decision = identifier == "Replace" ? replace : cancelButton(in: controls)
        guard let decision else { return false }
        return AXUIElementPerformAction(decision, "AXPress" as CFString) == .success
    }
    guard confirmed else {
        fputs("Unable to resolve the native overwrite prompt for \(filename).\n", stderr)
        return 14
    }
    print("Selected \(identifier) in the native overwrite prompt for \(filename)")
    return 0
}

// In column view the selected item's preview can hide its sibling list
// from AXChildren. Inspect only the last two columns of the private sheet.
func hasRuntimeWitness(_ panel: AXUIElement, named name: String) -> Bool {
    let visible = ["AXChildren", "AXVisibleChildren", "AXVisibleRows", "AXSelectedRows"]
    let witness: (AXUIElement) -> Bool = { matchesLabel($0, name) ||
        (name == ".runtime-visible.ini" && matchesLabel($0, ".runtime-visible")) }
    if findElement(in: [panel], children: visible, matching: witness) != nil { return true }
    guard let browser = findElement(in: [panel], children: visible, matching: {
        attribute($0, "AXRole") as? String == "AXBrowser"
    }), let columns = attribute(browser, "AXColumns") as? [AXUIElement] else { return false }
    return findElement(in: Array(columns.suffix(2)), children: visible + ["AXContents", "AXRows"],
                       matching: witness) != nil
}

func openPrivateConfig() -> Int32 {
    focusPrivatePanel(["Open"])
    let file = URL(fileURLWithPath: identifier).resolvingSymlinksInPath()
    let folder = file.deletingLastPathComponent()
    let fixture = folder.deletingLastPathComponent()
    let packagedFixture = isPrivateFixture(fixture) || isPrivateFixture(fixture, prefix: "flyenv-release-mongodb-")
    guard qdrantFixture != nil || (packagedFixture && folder.lastPathComponent.hasPrefix("FlyEnv-Config-Import-")
            && file.lastPathComponent == "FlyEnv-Input.conf")
            || (llamaPicker && file.lastPathComponent == "FlyEnv-Llama-Backup.json")
            || legacyPreferencesPicker || legacyVersionsPicker || legacySitesPicker || sitePathPicker || legacyToolsPicker || base64Picker || jsonConverterPicker || sslPicker || imagePicker,
          (try? file.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true
    else { return 6 }
    if qdrantFixture != nil || llamaPicker || legacyPreferencesPicker || legacyVersionsPicker || legacySitesPicker || sitePathPicker || legacyToolsPicker || base64Picker || jsonConverterPicker || sslPicker || imagePicker {
        _ = application.activate(options: [])
        guard waitFor({ NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }) else {
            let frontmost = NSWorkspace.shared.frontmostApplication?.bundleIdentifier ?? "unknown"
            fputs("The private test app could not become frontmost for the Open panel. Frontmost: \(frontmost)\n", stderr)
            return 18
        }
    }
    let titles = ["Open"]
    let navigation = navigatePanel(to: file, accepting: titles)
    guard navigation == 0 else { return navigation }
    let contents = ["AXChildren", "AXSheets", "AXContents", "AXRows", "AXColumns", "AXVisibleChildren"]
    var matchedFolder = false
    guard confirmPanel(accepting: titles, matching: { panel in
        if sitePathPicker || legacySitesPicker || isPrivateFixture(folder, prefix: "flyenv-runtime-files-") {
            // Go to Folder has already received and echoed the exact private
            // filename. Avoid enumerating every offscreen ancestor column.
            matchedFolder = panelShowsFolder(panel, folder)
            let visible = ["AXChildren", "AXVisibleChildren", "AXVisibleRows", "AXSelectedRows"]
            if isPrivateFixture(folder, prefix: "flyenv-runtime-files-") {
                guard matchedFolder else { return false }
                if action != "choose-search-ca" && !hasRuntimeWitness(panel, named: ".runtime-visible.ini") {
                    return false
                }
            }
            return matchedFolder && findElement(in: [panel], children: visible) {
                matchesLabel($0, file.lastPathComponent)
                    || matchesLabel($0, file.deletingPathExtension().lastPathComponent)
            } != nil
        }
        return panelShowsFolder(panel, folder) && findElement(in: [panel], children: contents) {
            matchesLabel($0, file.lastPathComponent)
        } != nil
    }) else {
        fputs("Unable to confirm the exact private configuration in the Open panel (folder matched: \(matchedFolder)).\n", stderr)
        return 13
    }
    print("Confirmed the private configuration in the native Open panel")
    return 0
}

func finderSelectedItem(_ file: URL, in window: AXUIElement, known: Bool, allowHiddenExtension: Bool) -> Bool {
    let names = (allowHiddenExtension ? [file.lastPathComponent, file.deletingPathExtension().lastPathComponent] : [file.lastPathComponent])
        .flatMap { [$0, $0.replacingOccurrences(of: ":", with: "/")] }
    var pending = [(window, false)]
    var visited = Set<AXUIElement>()
    while let (node, selectedByParent) = pending.popLast(), visited.count < 320 {
        guard visited.insert(node).inserted else { continue }
        let role = attribute(node, "AXRole") as? String ?? ""
        if selectedByParent || attribute(node, "AXSelected") as? Bool == true {
            if let url = fileURL(node, "AXURL") {
                if url.path == file.path { return true }
            } else if known && names.contains(where: { matchesLabel(node, $0) }) {
                return true
            }
        }
        // Descend through the view itself, never through other columns'
        // entire AXRows collections. Prioritize selected/visible rows.
        for attr in ["AXChildren", "AXSelectedRows", "AXSelectedChildren"] {
            guard let children = attribute(node, attr) as? [AXUIElement] else { continue }
            if attr == "AXChildren" && children.count > 128 { continue }
            let inherited = selectedByParent && ["AXRow", "AXCell"].contains(role)
            pending += children.map { ($0, inherited || attr != "AXChildren") }
        }
    }
    return false
}

// Finder column view can expose all /tmp siblings. Check only the small
// visible leaf lists for the unique file beside our private document.
func runtimeFinderMarker(_ marker: String, in window: AXUIElement) -> Bool {
    var pending = [window]
    var visited = Set<AXUIElement>()
    while let node = pending.popLast(), visited.count < 480 {
        guard visited.insert(node).inserted else { continue }
        if matchesLabel(node, marker) { return true }
        for name in ["AXChildren", "AXVisibleRows", "AXVisibleChildren"] {
            if let nodes = attribute(node, name) as? [AXUIElement], nodes.count <= 128 {
                pending.append(contentsOf: nodes)
            }
        }
    }
    return false
}

func verifyFinderReveal() -> Int32 {
    let file = URL(fileURLWithPath: identifier).resolvingSymlinksInPath()
    let folder = file.deletingLastPathComponent()
    let isJournal = file.lastPathComponent == "app.log" && folder.lastPathComponent == "app"
    let fixture = qdrantFixture ?? (isJournal ? folder.deletingLastPathComponent()
        : folder.deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent())
    let configuration = fixture.appendingPathComponent(qdrantFixture == nil ? "app/nginx/common/conf/nginx.conf" : "old copy/config/config.yaml").path
    let logs = ["access.log", "error.log"].map {
        fixture.appendingPathComponent("app/nginx/common/logs/" + $0).path
    }
    guard qdrantFixture != nil || (isPrivateFixture(fixture) && (isJournal || file.path == configuration || logs.contains(file.path))),
          let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first
    else { return 6 }
    let revealLabel = file.path == configuration ? "Show configuration in folder" : "Show log file in folder"
    let finderApp = AXUIElementCreateApplication(finder.processIdentifier)
    AXUIElementSetMessagingTimeout(finderApp, 0.6)
    let previous = Set(attribute(finderApp, "AXWindows") as? [AXUIElement] ?? [])
    let marker = "FlyEnv-Finder-Witness-" + fixture.lastPathComponent
    // The language test presses its exact reveal control through the attached host.
    let runtime = fixture.lastPathComponent.hasPrefix("flyenv-runtime-files-")
    var pressed = runtime
    if runtime { print("Ready to observe Finder"); fflush(stdout) }
    let end = Date().addingTimeInterval(12)
    while Date() < end && !application.isTerminated {
        if !pressed {
            let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
            if let reveal = findElement(in: windows, matching: {
                attribute($0, "AXRole") as? String == "AXButton"
                    && matchesLabel($0, revealLabel)
                    && attribute($0, "AXEnabled") as? Bool != false
            }) {
                pressed = AXUIElementPerformAction(reveal, "AXPress" as CFString) == .success
            }
        }
        if pressed {
            for window in (attribute(finderApp, "AXWindows") as? [AXUIElement] ?? []) {
                let exactFolder = ["AXDocument", "AXURL"].contains { fileURL(window, $0)?.path == folder.path }
                let isNew = !previous.contains(window)
                let privateMarker = !exactFolder && isNew && (runtime
                    ? runtimeFinderMarker(marker, in: window)
                    : findElement(in: [window]) { matchesLabel($0, marker) } != nil)
                guard exactFolder || privateMarker else { continue }
                let selected = runtime
                    ? finderSelectedItem(file, in: window, known: true, allowHiddenExtension: false)
                    : fileSelected(file, in: window)
                guard selected else { continue }
                let witness = exactFolder ? "folder URL" : "private folder marker"
                print("Finder \(witness) and selected \(file.lastPathComponent) confirmed")
                if isNew, let closeButton = attribute(window, "AXCloseButton"),
                   CFGetTypeID(closeButton) == AXUIElementGetTypeID() {
                    let button = unsafeBitCast(closeButton, to: AXUIElement.self)
                    if AXUIElementPerformAction(button, "AXPress" as CFString) == .success {
                        print("Closed the new private Finder window")
                    }
                }
                return 0
            }
        }
        Thread.sleep(forTimeInterval: 0.15)
    }
    fputs("Unable to confirm Finder's selection of the private \(file.lastPathComponent).\n", stderr)
    return 8
}

// Finder exposes all ancestor rows in column view. Follow the visible
// selection in the fixture window without walking unrelated directories.
func verifySiteSelection(_ file: URL, app finder: AXUIElement) -> Int32 {
    let folder = file.deletingLastPathComponent()
    var matchedWindow = false
    let found = waitFor {
        let windows = attribute(finder, "AXWindows") as? [AXUIElement] ?? []
        for window in windows {
            let known = ["AXDocument", "AXURL"].contains { fileURL(window, $0)?.path == folder.path }
            let columnFolder = file.hasDirectoryPath &&
                ["AXDocument", "AXURL"].contains { fileURL(window, $0)?.path == file.path }
            let title = attribute(window, "AXTitle") as? String
            guard known || columnFolder || title == folder.lastPathComponent ||
                    (file.hasDirectoryPath && title == file.lastPathComponent) else { continue }
            matchedWindow = true
            if finderSelectedItem(file, in: window, known: known || columnFolder, allowHiddenExtension: true) { return true }
        }
        return false
    }
    print("Finder fixture window=\(matchedWindow), exact selection=\(found)")
    return found ? 0 : 8
}

func verifyJsonConverterReveal() -> Int32 {
    guard base64Picker || jsonConverterPicker || sslPicker || qrPicker || siteFinder,
          let finder = NSRunningApplication.runningApplications(withBundleIdentifier: "com.apple.finder").first
    else { return 6 }
    let file = URL(fileURLWithPath: identifier).resolvingSymlinksInPath()
    let folder = file.deletingLastPathComponent()
    let marker = "FlyEnv-Finder-Witness-" + folder.deletingLastPathComponent().lastPathComponent
    let finderApp = AXUIElementCreateApplication(finder.processIdentifier)
    AXUIElementSetMessagingTimeout(finderApp, 0.6)
    if siteFinder || (qrPicker && (file.path.contains("/flyenv-host-row-") || file.path.contains("/flyenv-tomcat-site-"))) {
        return verifySiteSelection(file, app: finderApp)
    }
    guard waitFor({
        let windows = attribute(finderApp, "AXWindows") as? [AXUIElement] ?? []
        return windows.contains { window in
            let correctFolder = ["AXDocument", "AXURL"].contains { fileURL(window, $0) == folder }
            let contents = ["AXChildren", "AXContents", "AXRows", "AXVisibleChildren"]
            let matchesMarker = findElement(in: [window], children: contents) { matchesLabel($0, marker) } != nil
            if qrPicker && (correctFolder || matchesMarker) {
                print("Matched private QR directory by URL=\(correctFolder), witness=\(matchesMarker)")
            }
            return (correctFolder || matchesMarker) && fileSelected(file, in: window, children: contents)
        }
    }) else {
        fputs("Unable to confirm Finder's selection of the private tool export.\n", stderr)
        return 8
    }
    print("Finder selected the exact private tool export")
    return 0
}

func dragPrivateWindow() -> Int32 {
    guard identifier == "window-drag-region" else { return 6 }
    func position(_ element: AXUIElement) -> CGPoint? {
        guard let value = attribute(element, "AXPosition"), CFGetTypeID(value) == AXValueGetTypeID() else { return nil }
        var point = CGPoint.zero
        return AXValueGetValue(unsafeBitCast(value, to: AXValue.self), .cgPoint, &point) ? point : nil
    }
    func frontmost() -> Bool { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }
    var main: AXUIElement?
    guard waitFor({
        main = (attribute(app, "AXWindows") as? [AXUIElement])?.first
        return main != nil && frontmost()
    }), let main, let before = position(main), let size = attribute(main, "AXSize"),
       CFGetTypeID(size) == AXValueGetTypeID(), CGPreflightPostEventAccess()
    else { return 6 }
    var bounds = CGSize.zero
    guard AXValueGetValue(unsafeBitCast(size, to: AXValue.self), .cgSize, &bounds), bounds.width > 500
    else { return 6 }
    let start = CGPoint(x: before.x + bounds.width * 0.56, y: before.y + 12)
    let delta = CGPoint(x: 40, y: 28)
    let end = CGPoint(x: start.x + delta.x, y: start.y + delta.y)
    var hit: AXUIElement?
    var hitPID: pid_t = 0
    guard AXUIElementCopyElementAtPosition(AXUIElementCreateSystemWide(), Float(start.x), Float(start.y), &hit) == .success,
          let hit, AXUIElementGetPid(hit, &hitPID) == .success, hitPID == pid, frontmost(),
          let initialCursor = CGEvent(source: nil)?.location,
          let down = CGEvent(mouseEventSource: nil, mouseType: .leftMouseDown, mouseCursorPosition: start, mouseButton: .left)
    else { return 7 }
    down.post(tap: .cghidEventTap)
    var lastPoint = start
    for step in 1...8 {
        Thread.sleep(forTimeInterval: 0.065)
        guard frontmost() else { break }
        let factor = CGFloat(step) / 8
        lastPoint = CGPoint(x: start.x + delta.x * factor, y: start.y + delta.y * factor)
        CGEvent(mouseEventSource: nil, mouseType: .leftMouseDragged, mouseCursorPosition: lastPoint, mouseButton: .left)?
            .post(tap: .cghidEventTap)
    }
    CGEvent(mouseEventSource: nil, mouseType: .leftMouseUp, mouseCursorPosition: lastPoint, mouseButton: .left)?
        .post(tap: .cghidEventTap)
    var measured = CGPoint.zero
    let moved = waitFor {
        guard let after = position(main) else { return false }
        measured = CGPoint(x: after.x - before.x, y: after.y - before.y)
        return abs(measured.x - delta.x) <= 5 && abs(measured.y - delta.y) <= 5
    }
    if frontmost(), let cursor = CGEvent(source: nil)?.location,
       abs(cursor.x - end.x) < 2 && abs(cursor.y - end.y) < 2 {
        CGWarpMouseCursorPosition(initialCursor)
    }
    guard moved else {
        fputs("The private macOS window did not follow the drag from its title strip.\n", stderr)
        return 8
    }
    print("The private macOS window moved \(measured.x) by \(measured.y) points through its title strip")
    return 0
}

func verifyTabKeyboard() -> Int32 {
    guard identifier == "nginx-tabs" else { return 6 }
    func tab(_ id: String) -> AXUIElement? {
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        return findElement(in: windows) { attribute($0, "AXIdentifier") as? String == id }
    }
    func focused(_ id: String) -> Bool {
        guard let element = tab(id) else { return false }
        if attribute(element, "AXFocused") as? Bool == true { return true }
        guard let value = attribute(app, "AXFocusedUIElement"), CFGetTypeID(value) == AXUIElementGetTypeID()
        else { return false }
        return CFEqual(element, value)
    }
    let error = "tab-errorLog"
    let access = "tab-accessLog"
    guard let first = tab(error), attribute(first, "AXSelected") as? Bool == true else { return 6 }
    _ = AXUIElementSetAttributeValue(first, "AXFocused" as CFString, kCFBooleanTrue)
    guard waitFor({ focused(error) }) else {
        fputs("The private window did not report keyboard focus on the error log tab.\n", stderr)
        return 7
    }
    for (key, expected): (CGKeyCode, String) in [(124, access), (123, error)] {
        guard postKeyToPrivateWindow(key), waitFor({
            tab(expected).flatMap { attribute($0, "AXSelected") as? Bool } == true && focused(expected)
        }) else {
            fputs("The physical arrow key did not move focus and selection to \(expected).\n", stderr)
            return 8
        }
    }
    print("Native Left and Right keys moved selection and focus between the two log tabs")
    return 0
}

func hasVisibleMainWindow() -> Bool {
    let details = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
        as? [[String: Any]] ?? []
    return details.contains { window in
        guard window[kCGWindowOwnerPID as String] as? Int32 == pid,
              window[kCGWindowLayer as String] as? Int == 0,
              let bounds = window[kCGWindowBounds as String] as? [String: CGFloat]
        else { return false }
        return (bounds["Width"] ?? 0) >= 600
    }
}

func hidePrivateMainWindow() -> Int32 {
    let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
    guard identifier == "main", hasVisibleMainWindow(), let window = windows.first,
          let button = attribute(window, "AXCloseButton"), CFGetTypeID(button) == AXUIElementGetTypeID()
    else { return 6 }
    let close = unsafeBitCast(button, to: AXUIElement.self)
    _ = AXUIElementPerformAction(close, "AXPress" as CFString)
    guard waitFor({ !hasVisibleMainWindow() }) else { return 7 }
    print("The native close control hid the private main window")
    return 0
}

func trayMenuBar() -> AXUIElement? {
    guard let menu = attribute(app, "AXExtrasMenuBar"), CFGetTypeID(menu) == AXUIElementGetTypeID()
    else { return nil }
    return unsafeBitCast(menu, to: AXUIElement.self)
}

func flyEnvStatusItem() -> AXUIElement? {
    var item: AXUIElement?
    guard waitFor({
        guard let menuBar = trayMenuBar() else { return false }
        item = findElement(in: [menuBar]) {
            var owner: pid_t = 0
            guard AXUIElementGetPid($0, &owner) == .success && owner == pid else { return false }
            let role = attribute($0, "AXRole") as? String
            return ["AXMenuBarItem", "AXButton"].contains(role ?? "") && matchesLabel($0, "FlyEnv")
        }
        return item != nil
    }) else { return nil }
    return item
}

func chooseClassicTrayCommand() -> Int32 {
    guard runtimeClassicTray || phpClassicTray || ["Show Main Window", "显示主界面", "Redis", "Release Redis Archive Group"].contains(identifier),
          !hasVisibleMainWindow() else { return 6 }
    guard let item = flyEnvStatusItem() else {
        fputs("FlyEnv's status item was absent from the private app's AX extras menu bar.\n", stderr)
        return 7
    }
    _ = AXUIElementPerformAction(item, "AXPress" as CFString)
    var command: AXUIElement?
    guard waitFor({
        guard let menuBar = trayMenuBar() else { return false }
        command = findElement(in: [menuBar]) {
            attribute($0, "AXRole") as? String == "AXMenuItem" && matchesLabel($0, identifier)
                && attribute($0, "AXEnabled") as? Bool != false
        }
        return command != nil
    }), let command else {
        fputs("The native FlyEnv status menu did not expose \(identifier).\n", stderr)
        return 8
    }
    _ = AXUIElementPerformAction(command, "AXPress" as CFString)
    if identifier == "Show Main Window" || identifier == "显示主界面" {
        guard waitFor({ hasVisibleMainWindow() }) else { return 9 }
        print("The native FlyEnv status menu restored its private main window")
    } else {
        guard !hasVisibleMainWindow() else { return 9 }
        print("Selected \(identifier) in the native FlyEnv status menu while its window was hidden")
    }
    return 0
}

func openModernTray() -> Int32 {
    guard identifier == "FlyEnv", !hasVisibleMainWindow(), let item = flyEnvStatusItem() else { return 6 }
    _ = AXUIElementPerformAction(item, "AXPress" as CFString)
    var measured = CGSize.zero
    guard waitFor({
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        guard let popup = windows.first(where: { window in
            findElement(in: [window]) { attribute($0, "AXIdentifier") as? String == "tray-show" } != nil
        }), let size = attribute(popup, "AXSize"), CFGetTypeID(size) == AXValueGetTypeID(),
        AXValueGetValue(unsafeBitCast(size, to: AXValue.self), .cgSize, &measured)
        else { return false }
        return abs(measured.width - 270) < 1 && abs(measured.height - 435) < 1
    }), !hasVisibleMainWindow() else {
        fputs("The FlyEnv status item did not open the Modern panel at its expected size.\n", stderr)
        return 7
    }
    print("The real status item opened the \(measured.width) by \(measured.height) point Modern panel")
    return 0
}

func verifyModernTrayRestore() -> Int32 {
    guard identifier == "main", waitFor({
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        return hasVisibleMainWindow() && findElement(in: windows) {
            attribute($0, "AXIdentifier") as? String == "tray-show"
        } == nil
    }) else { return 6 }
    print("The Modern panel closed and restored the private main window")
    return 0
}

// Test only the copy under the private fixture root. WindowServer can report
// a window's owner and size even if the app's AX tree omits its descendants.
func verifyGeneralWindows() -> Int32 {
    guard application.bundleIdentifier == "com.flyenv.native.poc",
          let bundle = application.bundleURL?.resolvingSymlinksInPath(),
          bundle.lastPathComponent == "Private Test.app",
          isPrivateFixture(bundle.deletingLastPathComponent(), prefix: "flyenv-release-general-")
    else { return 2 }

    func owned(_ layer: Int) -> [CGRect] {
        let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
            as? [[String: Any]] ?? []
        return list.compactMap { row in
            guard row[kCGWindowOwnerPID as String] as? Int32 == pid,
                  row[kCGWindowLayer as String] as? Int == layer,
                  let bounds = row[kCGWindowBounds as String] as? [String: CGFloat] else { return nil }
            return CGRect(dictionaryRepresentation: bounds as CFDictionary)
        }
    }

    func panelOpen() -> Bool {
        let popup = owned(3)
        return popup.count == 1 && abs(popup[0].width - 270) < 1 && abs(popup[0].height - 435) < 1
    }

    func matches(_ state: String) -> Bool {
        let normal = owned(0)
        if state == "hidden" { return application.activationPolicy == .accessory && normal.isEmpty && owned(3).isEmpty }
        guard application.activationPolicy == .regular, owned(3).isEmpty,
              normal.filter({ $0.width >= 600 }).count == 1 else { return false }
        if state == "visible" { return normal.count == 1 }
        return state == "sheet" && normal.count == 2 && normal.contains { $0.width > 100 && $0.width < 600 }
    }

    if action == "general-state" {
        guard waitFor({ matches(identifier) }) else {
            fputs("Expected \(identifier), got policy \(application.activationPolicy.rawValue) and \(owned(0).map(\.size))\n", stderr)
            return 6
        }
        print("PID \(pid) \(identifier), policy \(application.activationPolicy.rawValue), windows \(owned(0).map(\.size))")
        return 0
    }

    if action == "general-overflow" {
        guard matches("hidden"), ["14", "17"].contains(identifier), let count = Int(identifier),
              let item = flyEnvStatusItem() else { return 6 }
        func items(_ parent: AXUIElement) -> [AXUIElement] {
            let children = attribute(parent, "AXChildren") as? [AXUIElement] ?? []
            guard children.count == 1, attribute(children[0], "AXRole") as? String == "AXMenu" else { return [] }
            let rows = attribute(children[0], "AXChildren") as? [AXUIElement] ?? []
            return rows.filter { !(attribute($0, "AXTitle") as? String ?? "").isEmpty }
        }
        func labels(_ rows: [AXUIElement]) -> [String] {
            rows.compactMap { attribute($0, "AXTitle") as? String }
        }
        let names = (1...count).map { String(format: "General Test %02d", $0) }
        let top = ["Not Running"] + Array(names.prefix(14)) + (count > 14 ? ["More"] : []) + ["Show Main Window", "Exit"]
        guard waitFor({
            let rows = items(item)
            guard labels(rows) == top else { return false }
            return count == 14 || labels(items(rows[15])) == Array(names.dropFirst(14))
        }) else { return 7 }
        print("Verified 15 top-level controls, \(count - 14) in More, Show and Exit at the top level")
        return 0
    }

    // These events only go to this test PID, never the frontmost process.
    guard CGPreflightPostEventAccess() else { return 3 }
    func key(_ code: CGKeyCode, shift: Bool = false) -> Bool {
        guard !application.isTerminated,
              let down = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: true),
              let up = CGEvent(keyboardEventSource: nil, virtualKey: code, keyDown: false) else { return false }
        for event in [down, up] {
            event.flags = shift ? .maskShift : []
            event.postToPid(pid)
        }
        Thread.sleep(forTimeInterval: 0.18)
        return true
    }

    if action == "general-cancel" {
        guard identifier == "sheet", matches("sheet"), key(53) else { return 6 }
        return 0
    }

    guard action == "general-modern", ["dismiss", "show", "exit"].contains(identifier),
          matches("hidden"), let item = flyEnvStatusItem(),
          AXUIElementPerformAction(item, "AXPress" as CFString) == .success,
          waitFor({ panelOpen() && owned(0).isEmpty }) else { return 7 }
    print("PID \(pid) opened the 270 × 435 pt Modern panel")
    Thread.sleep(forTimeInterval: 0.25)
    if identifier == "dismiss" { return panelOpen() && key(53) ? 0 : 8 }

    // With all services hidden, Tab backwards reaches Exit, then Show.
    // The caller checks for the exit prompt to distinguish these commands.
    for _ in 0..<(identifier == "exit" ? 1 : 2) {
        guard panelOpen(), key(48, shift: true) else { return 8 }
    }
    return panelOpen() && key(49) ? 0 : 8
}

if generalTrayHost && action == "inspect-general-tray" {
    guard let item = flyEnvStatusItem() else { exit(6) }
    let children = attribute(item, "AXChildren") as? [AXUIElement] ?? []
    if identifier == "classic" || identifier == "classic-zh" {
        let commands = identifier == "classic" ? ["Show Main Window", "Exit"] : ["显示主界面", "退出"]
        for title in commands {
            guard findElement(in: children, matching: {
                attribute($0, "AXRole") as? String == "AXMenuItem" && matchesLabel($0, title)
            }) != nil else { exit(7) }
        }
        print("Host \(pid) classic menu with \(commands)")
    } else {
        guard children.isEmpty, AXUIElementPerformAction(item, "AXPress" as CFString) == .success else { exit(8) }
        print("Host \(pid) modern status item pressed")
    }
    exit(0)
}

if action.hasPrefix("general-") { exit(verifyGeneralWindows()) }
if action == "hide-private-main" { exit(hidePrivateMainWindow()) }
if action == "choose-classic-tray-command" { exit(chooseClassicTrayCommand()) }
if action == "open-modern-tray" { exit(openModernTray()) }
if action == "verify-modern-tray-restore" { exit(verifyModernTrayRestore()) }
if action == "end-language-menu" {
    // The General dropdown virtualizes rows. End reveals both Chinese
    // options without committing a selection. Only target the open list.
    guard identifier == "Language", application.bundleIdentifier == "com.flyenv.native.poc",
          CGPreflightPostEventAccess(), waitFor({
              guard let menu = findControl() else { return false }
              return attribute(menu, "AXRole") as? String == "AXComboBox"
                  && attribute(menu, "AXExpanded") as? Bool == true
          }),
          let down = CGEvent(keyboardEventSource: nil, virtualKey: 119, keyDown: true),
          let up = CGEvent(keyboardEventSource: nil, virtualKey: 119, keyDown: false)
    else { exit(6) }
    down.postToPid(pid)
    up.postToPid(pid)
    exit(0)
}
if action == "click-visible-choice" { exit(clickVisibleChoice()) }
if action == "type-new-site-alias" { exit(typeNewSiteAlias()) }
if action == "drag-private-window" { exit(dragPrivateWindow()) }
if action == "verify-tab-keyboard" { exit(verifyTabKeyboard()) }
if action == "verify-finder-selection" { exit(verifyFinderReveal()) }
if action == "watch-finder-installation" { exit(watchFinderInstallation()) }
if action == "choose-private-folder" { exit(choosePrivateFolder()) }
if ["export-private-config", "export-to-new-private-folder"].contains(action) { exit(exportPrivateConfig()) }
if action == "decide-config-overwrite" || (action.hasPrefix("runtime-overwrite-") && qdrantFixture != nil) {
    exit(decideConfigOverwrite())
}
if action == "import-private-config" { exit(openPrivateConfig()) }
if action == "choose-search-ca" && qdrantFixture != nil { exit(openPrivateConfig()) }
if action == "import-private-legacy-preferences" && legacyPreferencesPicker { exit(openPrivateConfig()) }
if action == "import-private-legacy-versions" && legacyVersionsPicker { exit(openPrivateConfig()) }
if action == "export-private-sites" && siteBackupPicker { exit(exportPrivateConfig()) }
if action == "verify-site-save-folder" && (siteBackupPicker || qrPicker || qdrantFixture != nil) { exit(verifySiteFolder(open: false)) }
if action == "verify-site-open-folder" && (legacySitesPicker || qdrantFixture != nil) { exit(verifySiteFolder(open: true)) }
if action == "import-site-tls-file" && sitePathPicker { exit(openPrivateConfig()) }
if action == "import-private-legacy-sites" && legacySitesPicker { exit(openPrivateConfig()) }
if action == "import-private-legacy-tools" && legacyToolsPicker { exit(openPrivateConfig()) }
if action == "import-private-json-converter" && jsonConverterPicker { exit(openPrivateConfig()) }
if action == "export-private-json-converter" && jsonConverterPicker { exit(exportPrivateConfig()) }
if action == "import-private-ca" && sslPicker { exit(openPrivateConfig()) }
if action == "verify-ca-reveal" && sslPicker { exit(verifyJsonConverterReveal()) }
if action == "verify-json-converter-reveal" && jsonConverterPicker { exit(verifyJsonConverterReveal()) }
if action == "import-private-image" && imagePicker { exit(openPrivateConfig()) }
if action == "import-base64" && base64Picker { exit(openPrivateConfig()) }
if action == "verify-base64-reveal" && base64Picker { exit(verifyJsonConverterReveal()) }
if action.hasPrefix("export-base64") && base64Picker {
    let result = exportPrivateConfig()
    if result == 0 && action != "export-base64" { exit(decideConfigOverwrite()) }
    exit(result)
}
if action == "verify-qr-reveal" && qrPicker { exit(verifyJsonConverterReveal()) }
if action == "verify-site-reveal" && siteFinder { exit(verifyJsonConverterReveal()) }
// The sheet's backdrop is not a pressable NSH node. Exercise a real click
// inside the isolated test window, just to the left of the 75% drawer.
if action == "press-vhost-backdrop" && siteFinder {
    guard identifier.hasSuffix("/app/hosts/vhost/nginx/101.conf"), CGPreflightPostEventAccess() else { exit(2) }
    let active = { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }
    AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    guard waitFor(active), let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as? [[String: Any]]
    else { exit(18) }
    let frames = windows.filter { $0["kCGWindowOwnerPID"] as? Int32 == pid }
        .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
        .filter { $0.width == 1200 && $0.height >= 800 }
    guard frames.count == 1, let frame = frames.first else { exit(3) }
    let point = CGPoint(x: frame.minX + 275, y: frame.maxY - 400)
    for type in [CGEventType.leftMouseDown, .leftMouseUp] {
        guard active(), let event = CGEvent(mouseEventSource: nil, mouseType: type, mouseCursorPosition: point,
                                            mouseButton: .left) else { exit(4) }
        event.postToPid(pid)
    }
    exit(0)
}
// Finder owns focus after reveal. Reacquire only the isolated Site test host.
// Keep a real hover until AXPress so a native mouse move cannot dismiss the card.
func pressSiteQR() -> Int32 {
    let fixture = URL(fileURLWithPath: identifier).resolvingSymlinksInPath()
    guard isPrivateFixture(fixture, prefix: "flyenv-host-row-")
            || isPrivateFixture(fixture, prefix: "flyenv-tomcat-site-"),
          let x = readLine().flatMap(Double.init), let y = readLine().flatMap(Double.init),
          (0..<1200).contains(x), (0..<800).contains(y), CGPreflightPostEventAccess()
    else { return 2 }
    let active = { NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }
    AXUIElementSetAttributeValue(app, kAXFrontmostAttribute as CFString, kCFBooleanTrue)
    guard waitFor(active), let windows = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as? [[String: Any]]
    else { return 18 }
    let frames = windows.filter { $0["kCGWindowOwnerPID"] as? Int32 == pid }
        .compactMap { CGRect(dictionaryRepresentation: $0["kCGWindowBounds"] as! CFDictionary) }
        .filter { $0.width == 1200 && $0.height >= 800 }
    guard frames.count == 1, let frame = frames.first else { return 3 }
    let old = CGEvent(source: nil)?.location
    defer { if let old { CGWarpMouseCursorPosition(old) } }
    func move(_ x: Double, _ y: Double) -> Bool {
        let point = CGPoint(x: frame.minX + x, y: frame.maxY - 800 + y)
        guard active(), let event = CGEvent(mouseEventSource: nil, mouseType: .mouseMoved,
              mouseCursorPosition: point, mouseButton: .left) else { return false }
        event.post(tap: .cghidEventTap)
        return true
    }
    guard move(80, 90) else { return 4 }
    Thread.sleep(forTimeInterval: 0.85)
    guard move(x, y) else { return 4 }
    Thread.sleep(forTimeInterval: 1.4)
    var download: AXUIElement?
    guard waitFor({
        let windows = attribute(app, "AXWindows") as? [AXUIElement] ?? []
        download = findElement(in: windows) {
            attribute($0, "AXIdentifier") as? String == "url-qr-save" ||
                (attribute($0, "AXRole") as? String == "AXButton" && matchesLabel($0, "Download QR code"))
        }
        return download != nil
    }), let download, active() else { return 19 }
    return AXUIElementPerformAction(download, "AXPress" as CFString) == .success ? 0 : 20
}
if action == "press-site-qr" && qrPicker { exit(pressSiteQR()) }
if action.hasPrefix("export-qr") && qrPicker {
    let result = exportPrivateConfig()
    if result == 0 && ["export-qr-Cancel", "export-qr-Replace"].contains(action) {
        exit(decideConfigOverwrite())
    }
    exit(result)
}
if action == "export-private-image" && imagePicker { exit(exportPrivateConfig()) }

if ["cancel-open-panel", "cancel-save-panel"].contains(action),
   let fixture = qdrantFixture, isPrivateFixture(fixture, prefix: "flyenv-runtime-files-") {
    focusPrivatePanel(action == "cancel-save-panel" ? ["Save"] : ["Open", "Choose", "Select"])
    _ = application.activate(options: [])
    guard waitFor({ NSWorkspace.shared.frontmostApplication?.processIdentifier == pid }) else { exit(18) }
}
let deadline = Date().addingTimeInterval(14)
while Date() < deadline && !application.isTerminated {
    if ["cancel-folder-panel", "cancel-open-panel", "cancel-save-panel"].contains(action),
       let panel = filePanel(accepting: action == "cancel-save-panel" ? ["Save"] : ["Open", "Choose", "Select"]),
       let cancel = cancelButton(in: panel) {
        guard AXUIElementPerformAction(cancel, "AXPress" as CFString) == .success else { exit(4) }
        print("Cancelled the native AppKit \(action.replacingOccurrences(of: "cancel-", with: ""))")
        exit(0)
    }
    let node = findControl()
    if action == "absent" && node == nil { exit(0) }
    if let node {
        if ["wait", "wait-label"].contains(action) { exit(0) }
        if action == "selected", attribute(node, "AXSelected") as? Bool == true { exit(0) }
        if action == "enabled", attribute(node, "AXEnabled") as? Bool == true { exit(0) }
        if action == "disabled", attribute(node, "AXEnabled") as? Bool == false { exit(0) }
        if ["press", "press-label", "press-title", "press-combo", "press-choice"].contains(action),
           attribute(node, "AXEnabled") as? Bool != false {
            let result = AXUIElementPerformAction(node, "AXPress" as CFString)
            if result == .success { exit(0) }
            fputs("AXPress returned \(result.rawValue) for \(identifier)\n", stderr)
            exit(4)
        }
    }
    Thread.sleep(forTimeInterval: 0.10)
}
fputs("Packaged window control unavailable for \(action): \(identifier)\n", stderr)
exit(5)
