use super::*;
use std::net::TcpStream;
const KEY: &str = "kafka";

#[cfg(test)]
pub(super) fn verify(base: &Path, url: &str) -> Result<()> {
    let root = base.join("data");
    let app = open(&root)?;
    let package = fs::read(base.join("kafka-package"))?;
    let digest = format!("{:x}", Sha256::digest(&package));
    let artifact = format!("{url}/demo.flyenv-plugin");
    fs::write(base.join("demo.flyenv-plugin"), package)?;
    fs::write(base.join("registry.json"),json!({"plugins":[{"id":KEY,"name":"Kafka","apiVersion":1,"version":"0.1.5","artifact":{"url":artifact,"sha256":digest}}]}).to_string())?;
    let mut request = confirmed("0.1.5")?;
    request["id"] = json!(KEY);
    let status = || call(&app, "kafka.status", json!({}));
    assert!(status().is_err());
    assert!(!root.join(KEY).exists());
    assert_eq!(
        call(
            &app,
            "settings.activateOfflineLicense",
            json!({"code":PROOF.trim()})
        )?,
        "active"
    );
    assert_eq!(call(&app, "plugins.install", request)?, true);
    assert_eq!(status()?["state"], "stopped");
    let bin = env::var("FLYENV_TEST_KAFKA_BIN").unwrap();
    let dir = Path::new(&bin).ancestors().nth(2).unwrap();
    assert_eq!(app.selected_scan_directory(KEY, dir)?, dir);
    let scan = call(
        &app,
        "application.installed",
        json!({"targets":[{"module":KEY,"dirs":[dir]}],"mode":"refresh"}),
    )?;
    let row = scan[0]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["bin"] == bin)
        .unwrap_or_else(|| panic!("{scan}"));
    let version = row["version"].as_str().unwrap();
    let mut prefs = call(&app, "kafkaPreferences.get", json!({}))?;
    prefs["selected"] = json!(bin);
    prefs["dirs"] = json!([dir]);
    call(&app, "kafkaPreferences.save", prefs)?;
    let snapshot = call(&app, "application.commandEnvironment", json!({}))?;
    assert_eq!(snapshot["isolated"], true);
    let path = call(
        &app,
        "application.setCommandPath",
        json!({"module":KEY,"bin":bin,"enabled":true,"confirmed":false,"revision":snapshot["revision"]}),
    )?;
    assert_eq!(path["managed"][0], bin);
    let alias = call(
        &app,
        "application.changeAlias",
        json!({"module":KEY,"bin":bin,"name":"kafkatest","confirmed":false,"revision":path["revision"]}),
    )?;
    assert_eq!(alias["aliases"][0]["bin"], bin);
    let java = call(&app, "kafka.ext.javaBindings", json!({"refresh":true}))?;
    let chosen = &java["bindings"][&bin];
    assert!(
        chosen["javaMajor"].as_u64().is_some_and(|n| n >= 17),
        "{java}"
    );
    let args = json!({"bin":bin,"javaHome":chosen["javaHome"]});
    assert_eq!(
        call(&app, "kafka.ext.setJavaBinding", args.clone())?,
        *chosen
    );
    let file = call(&app, "kafka.configRead", json!({"target":bin}))?;
    let defaults = call(&app, "kafka.configDefault", json!({"target":bin}))?;
    assert_eq!(file["text"], defaults);
    let a = TcpListener::bind(("127.0.0.1", 0))?;
    let b = TcpListener::bind(("127.0.0.1", 0))?;
    let address = a.local_addr()?;
    let controller = b.local_addr()?;
    let text = defaults
        .as_str()
        .unwrap()
        .replace("127.0.0.1:9092", &address.to_string())
        .replace("127.0.0.1:9093", &controller.to_string());
    assert!(text.contains("\\u6d4b\\u8bd5 Kafka "));
    let save = json!({"text":text,"revision":file["revision"]});
    call(&app, "kafka.configSave", save.clone())?;
    assert!(call(&app, "kafka.configSave", save).is_err());
    drop((a, b));
    let list = || call(&app, "kafka.ext.fetchTopics", args.clone());
    assert!(list().unwrap_err().message.contains(&address.to_string()));
    let start = || call(&app, "kafka.start", json!({"bin":bin}));
    let running = start()?;
    assert_eq!(running["state"], "running");
    assert_eq!(start()?["pid"], running["pid"]);
    assert!(call(&app, "kafka.ext.setJavaBinding", args.clone()).is_err());
    let meta = root
        .join(KEY)
        .join(format!("kafka-{version}/data/meta.properties"));
    let initial = fs::read(&meta)?;
    assert_eq!(list()?, json!([]));
    let mut create = args.clone();
    create["name"] = json!(" test-topic ");
    create["partitions"] = json!(101);
    assert!(call(&app, "kafka.ext.createTopic", create.clone()).is_err());
    create["partitions"] = json!(2);
    assert_eq!(call(&app, "kafka.ext.createTopic", create)?, true);
    assert_eq!(list()?, json!(["test-topic"]));
    call(&app, "kafka.stop", json!({}))?;
    assert!(TcpStream::connect(address).is_err());
    assert_eq!(start()?["state"], "running");
    assert_eq!(initial, fs::read(&meta)?);
    assert_eq!(list()?, json!(["test-topic"]));
    let mut delete = args.clone();
    delete["name"] = json!("test-topic");
    assert_eq!(call(&app, "kafka.ext.deleteTopic", delete)?, true);
    assert_eq!(list()?, json!([]));
    call(&app, "plugins.toggle", json!({"id":KEY,"enabled":false}))?;
    assert!(status().is_err());
    assert!(TcpStream::connect(address).is_err() && TcpStream::connect(controller).is_err());
    assert_eq!(initial, fs::read(&meta)?);
    println!(
        "Kafka {version}, Java {}, two loopback ports, UTF-16 config, persistent KRaft and Topics lifecycle passed",
        chosen["javaMajor"]
    );
    app.shutdown()
}
