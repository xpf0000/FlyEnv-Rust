// The FlyEnv template defines snippets and imports, with no example server.
pub fn http_site(file: &serde_json::Value, port: u16) -> String {
    let root = std::path::Path::new(file["path"].as_str().unwrap())
        .parent()
        .unwrap()
        .join("www");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("index.html"), "<h1>FlyEnv Caddy</h1>\n").unwrap();
    format!(
        "{}\nhttp://127.0.0.1:{port} {{\n\tbind 127.0.0.1\n\troot * \"{}\"\n\tfile_server\n\tlog\n}}\n",
        file["text"].as_str().unwrap(),
        root.display()
    )
}
