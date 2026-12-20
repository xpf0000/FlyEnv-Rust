fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/capturer");
        for framework in [
            "AppKit",
            "Carbon",
            "CoreGraphics",
            "ScreenCaptureKit",
            "QuartzCore",
        ] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
        cc::Build::new()
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .flag("-Wno-deprecated-declarations")
            .file("src/capturer/Host.m")
            .file("src/capturer/Output.m")
            .file("src/capturer/Editor.m")
            .compile("flyenv_capture");
    }
}
