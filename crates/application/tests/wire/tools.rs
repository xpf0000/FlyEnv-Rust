use flyenv_application::AppContext;
use serde_json::{Value, json};

pub fn samples(app: &AppContext) -> Value {
    let sample = |name: &str, args: Value| {
        let actual = app
            .request(&format!("tools.ext.{name}"), &args.to_string())
            .unwrap();
        json!({"args": args, "result": serde_json::from_str::<Value>(&actual).unwrap()})
    };
    let favorites = sample("favorites", json!({}));
    let liked = sample(
        "setFavorite",
        json!({"id":"url-parse", "liked":true, "revision":favorites["result"]["revision"]}),
    );
    assert_eq!(liked["result"]["items"], json!(["url-parse"]));
    let base64 = sample(
        "convertBase64",
        json!({"direction":"encode","text":"😀","urlSafe":true}),
    );
    assert_eq!(base64["result"], json!({"text":"8J-YgA"}));
    let url = sample(
        "parseUrl",
        json!({"url":"https://user:pass@localhost:8080/path?tag=first&tag=last&blank="}),
    );
    assert_eq!(
        url["result"]["params"],
        json!([{"name":"tag","value":"last"},{"name":"blank","value":""}])
    );
    let uri = sample(
        "convertUriComponent",
        json!({"direction":"encode","text":"a b+"}),
    );
    assert_eq!(uri["result"], json!({"text":"a%20b%2B"}));
    json!({"favorites":favorites,"setFavorite":liked,"convertBase64":base64,"parseUrl":url,"convertUriComponent":uri})
}
