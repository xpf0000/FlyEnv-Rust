use super::*;
use machine::{Machine, number, text};
use serde_json::Value;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct Connection {
    pub name: String,
    pub uri: String,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Inventory {
    image_error: String,
    container_error: String,
    machine: Machine,
    connection: Connection,
    containers: Vec<Container>,
    images: Vec<Image>,
}
#[derive(Serialize)]
struct Port {
    inside: u32,
    outside: u32,
}
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Container {
    id: String,
    names: Vec<String>,
    image: String,
    image_id: String,
    mounts: Vec<String>,
    networks: Vec<String>,
    command: Vec<String>,
    running: bool,
    ports: Vec<Port>,
}
#[derive(Serialize)]
struct Image {
    id: String,
    names: Vec<String>,
    tag: String,
    size: u64,
    created: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Selection {
    pub name: String,
    pub connection: Connection,
    pub id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Action {
    selection: Selection,
    action: String,
    confirmed: bool,
}

pub(super) fn strings(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}
fn container(v: &Value) -> Container {
    let ports = v["Ports"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| Port {
            inside: number(&row["container_port"]),
            outside: number(&row["host_port"]),
        })
        .collect();
    Container {
        id: text(&v["Id"]),
        names: strings(&v["Names"]),
        image: text(&v["Image"]),
        image_id: text(&v["ImageID"]),
        mounts: strings(&v["Mounts"]),
        networks: strings(&v["Networks"]),
        command: strings(&v["Command"]),
        running: v["State"] == "running",
        ports,
    }
}
fn image(v: &Value) -> Image {
    Image {
        id: text(&v["Id"]),
        names: strings(&v["Names"]),
        tag: text(&v["Tag"]),
        size: v["Size"]
            .as_u64()
            .or_else(|| v["Size"].as_str()?.parse().ok())
            .unwrap_or_default(),
        created: text(&v["CreatedAt"]),
    }
}
fn choose(machine: &str, rootful: bool, rows: &[Value]) -> Connection {
    let root = format!("{machine}-root");
    let own = rows
        .iter()
        .filter(|r| r["Name"] == machine || r["Name"] == root);
    let preferred = own
        .clone()
        .find(|r| r["Default"] == true)
        .or_else(|| {
            own.clone().find(|r| {
                if rootful {
                    r["Name"] == root
                } else {
                    r["Name"] == machine
                }
            })
        })
        .or_else(|| own.clone().next());
    preferred
        .map(|v| Connection {
            name: text(&v["Name"]),
            uri: text(&v["URI"]),
        })
        .unwrap_or_else(|| Connection {
            name: machine.into(),
            uri: String::new(),
        })
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Query {
    pub name: String,
    pub panel: String,
}
impl Profile {
    pub fn connection(&self, name: &str) -> Result<(Machine, Connection)> {
        let machine = self.inspect(name)?;
        if machine.state != "running" {
            return Err(invalid());
        }
        let destinations = self.json(&["system", "connection", "ls", "--format", "json"])?;
        let connection = choose(name, machine.rootful, &destinations);
        Ok((machine, connection))
    }
    pub fn inventory(&self, name: &str, panel: &str) -> Result<Inventory> {
        let (machine, connection) = self.connection(name)?;
        let c = &connection.name;
        if !matches!(panel, "Image" | "Container" | "All") {
            return Err(invalid());
        }
        let ps = if panel == "Image" {
            Ok(Vec::new())
        } else {
            self.json(&["--connection", c, "ps", "-a", "--format", "json"])
        };
        check_active()?;
        let list = if panel == "Container" {
            Ok(Vec::new())
        } else {
            self.json(&["--connection", c, "images", "--format", "json"])
        };
        let container_error = ps
            .as_ref()
            .err()
            .map(|e| e.message.clone())
            .unwrap_or_default();
        let image_error = list
            .as_ref()
            .err()
            .map(|e| e.message.clone())
            .unwrap_or_default();
        let containers = ps.unwrap_or_default().iter().rev().map(container).collect();
        let images = list.unwrap_or_default().iter().map(image).collect();
        Ok(Inventory {
            container_error,
            image_error,
            machine,
            connection,
            containers,
            images,
        })
    }
    pub fn validate(&self, s: &Selection, is_image: bool) -> Result<Vec<String>> {
        if !valid_name(&s.id) || s.connection.uri.is_empty() {
            return Err(invalid());
        }
        let (_, current) = self.connection(&s.name)?;
        if s.connection != current {
            return Err(invalid());
        }
        let list = if is_image {
            self.json(&["--connection", &current.name, "images", "--format", "json"])?
        } else {
            self.json(&[
                "--connection",
                &current.name,
                "ps",
                "-a",
                "--format",
                "json",
            ])?
        };
        let row = list.iter().find(|v| v["Id"] == s.id).ok_or_else(invalid)?;
        Ok(strings(&row["Names"]))
    }
    pub fn container_info(&self, s: Selection) -> Result<String> {
        self.validate(&s, false)?;
        let rows = self.json(&[
            "--connection",
            &s.connection.name,
            "inspect",
            &s.id,
            "--format",
            "json",
        ])?;
        let row = rows.first().ok_or_else(invalid)?;
        serde_json::to_string(row).map_err(|e| Error::new("cli", e))
    }
}
impl Podman {
    pub(super) fn resource_action(&self, r: Action) -> Result<bool> {
        let s = r.selection;
        self.exclusive(&s.name, |p| {
            let c = &s.connection.name;
            let id = &s.id;
            p.validate(&s, r.action == "removeImage")?;
            match r.action.as_str() {
                "start" | "stop" => p.pod(&["--connection", c, &r.action, id])?,
                "remove" if r.confirmed => p.pod(&["--connection", c, "rm", "-f", id])?,
                "removeImage" if r.confirmed => {
                    p.pod(&["--connection", c, "rmi", "-f", "--", id])?
                }
                _ => return Err(invalid()),
            };
            Ok(true)
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn rootful_destination_follows_own_default() {
        let mut rows = [
            json!({"Name":"other","Default":true}),
            json!({"Name":"vm","URI":"ssh://user"}),
            json!({"Name":"vm-root","Default":true,"URI":"ssh://root"}),
        ];
        assert_eq!(choose("vm", false, &rows).uri, "ssh://root");
        rows[2]["Default"] = false.into();
        assert_eq!(choose("vm", false, &rows).name, "vm");
        assert_eq!(choose("vm", true, &rows).name, "vm-root");
        rows[1]["Default"] = true.into();
        assert_eq!(choose("vm", true, &rows).name, "vm");
        assert_eq!(choose("vm", false, &rows[2..]).name, "vm-root");
        assert_eq!(choose("vm", false, &[]).name, "vm");
    }
    #[test]
    fn portless_and_command_array() {
        let mut row = json!({"Id":"web","Names":["test"],"Ports":null,"Command":["echo","two words"],"State":"running"});
        let item = container(&row);
        assert!(item.running && item.ports.is_empty());
        assert_eq!(item.command, ["echo", "two words"]);
        row["Ports"] = json!([{"container_port":80,"host_port":8080}]);
        assert_eq!(container(&row).ports[0].outside, 8080);
        assert_eq!(image(&json!({"Size":"4096"})).size, 4096);
    }
}
