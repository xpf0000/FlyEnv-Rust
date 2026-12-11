use flyenv_application::AppContext;
use serde_json::{Value, json};
use std::path::Path;

pub fn samples(app: &AppContext, root: &Path) -> Value {
    let call = |name: &str, args: Value| {
        let actual = app
            .request(&format!("cron.ext.{name}"), &args.to_string())
            .unwrap();
        serde_json::from_str::<Value>(&actual).unwrap()
    };
    let sample =
        |name: &str, args: Value| json!({"args": args, "result": call(name, args.clone())});
    let jobs = sample("jobs", json!({}));
    let command = if cfg!(windows) {
        "echo cron-wire"
    } else {
        "printf cron-wire"
    };
    let saved = sample(
        "saveJob",
        json!({
            "revision": jobs["result"]["revision"], "hostId": 71,
            "draft": {"name":"Cron smoke","command":command,"schedule":"* * * * *","enabled":false,"workDir":root,"description":"private fixture"}
        }),
    );
    let id = &saved["result"]["jobs"][0]["id"];
    let target = json!({"revision": saved["result"]["revision"], "id": id});
    let result = sample("runJob", target.clone());
    assert_eq!(result["result"]["exitCode"], 0);
    assert!(
        result["result"]["output"]
            .as_str()
            .unwrap()
            .contains("cron-wire")
    );
    let history = sample("history", json!({"id": id,"limit":50}));
    assert_eq!(history["result"][0], result["result"]);
    let removed = sample("removeJob", target);
    assert_eq!(removed["result"]["jobs"], json!([]));
    json!({"jobs":jobs,"saveJob":saved,"runJob":result,"history":history,"removeJob":removed})
}
