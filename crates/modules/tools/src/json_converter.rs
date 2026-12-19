//! Structured text conversion for the developer toolbox.
use flyenv_shared::{Error, Result};
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::io::Cursor;

const LIMIT: usize = 8 * 1024 * 1024;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
enum Node {
    Null,
    Bool(bool),
    Signed(i64),
    Unsigned(u64),
    Float(f64),
    String(String),
    Array(Vec<Node>),
    Object(IndexMap<String, Node>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Input {
    text: String,
    target: String,
    sort: String,
}

#[derive(Serialize)]
pub(crate) struct Output {
    text: String,
    detected: String,
    language: String,
}

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::new("jsonConverter", message)
}

pub(crate) fn convert(input: Input) -> Result<Output> {
    if input.text.len() > LIMIT {
        return Err(invalid("The converter input exceeds 8 MiB"));
    }
    let (detected, mut data) = parse(&input.text)?;
    match input.sort.as_str() {
        "none" => {}
        "asc" => sort(&mut data, false),
        "desc" => sort(&mut data, true),
        _ => return Err(invalid("Unknown sort order")),
    }
    let (language, text) = match input.target.as_str() {
        "json" => ("json", json_pretty(&data)?),
        "json-minify" => ("json", serde_json::to_string(&data).map_err(invalid)?),
        "js" => ("javascript", javascript_value(&data, 0)),
        "ts" => ("typescript", typescript(&data)),
        "php" => ("php", php_output(&data)),
        "goStruct" => ("go", go_struct(&data, false)),
        "goBson" => ("go", go_bson(&data)),
        "rustSerde" => ("rust", rust_serde(&data)),
        "Java" => ("java", java_class(&data)),
        "Kotlin" => ("kotlin", kotlin_class(&data)),
        "MySQL" => ("mysql", mysql_schema(&data)),
        "JSDoc" => ("javascript", jsdoc(&data)),
        "yaml" => ("yaml", serde_yaml_ng::to_string(&data).map_err(invalid)?),
        "xml" => ("xml", render_xml(&data)?),
        "plist" => {
            let mut bytes = Vec::new();
            plist::to_writer_xml(&mut bytes, &data).map_err(invalid)?;
            ("xml", String::from_utf8(bytes).map_err(invalid)?)
        }
        "toml" => ("toml", toml::to_string_pretty(&data).map_err(invalid)?),
        _ => return Err(invalid("Unsupported output format")),
    };
    Ok(Output {
        text,
        detected: detected.into(),
        language: language.into(),
    })
}

fn parse(text: &str) -> Result<(&'static str, Node)> {
    if text.trim().is_empty() {
        return Err(invalid("Enter structured data"));
    }
    if let Ok(value) = json5::from_str(text) {
        return Ok(("JSON", value));
    }
    if let Ok(value) = parse_php(text) {
        return Ok(("PHP", value));
    }
    if let Ok(value) = plist::from_reader(Cursor::new(text.as_bytes())) {
        return Ok(("PList", value));
    }
    if let Ok(xml) = roxmltree::Document::parse(text) {
        let root = xml.root_element();
        return Ok((
            "XML",
            Node::Object(IndexMap::from([(
                root.tag_name().name().into(),
                xml_node(root),
            )])),
        ));
    }
    if let Ok(value) = serde_yaml_ng::from_str::<Node>(text) {
        if !matches!(&value, Node::String(string) if string == text.trim()) {
            return Ok(("YAML", value));
        }
    }
    if let Ok(value) = toml::from_str(text) {
        return Ok(("TOML", value));
    }
    if let Ok(url) = url::Url::parse(text) {
        let params = url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), Node::String(value.into_owned())))
            .collect();
        let property = |key: &str, value: String| (key.into(), Node::String(value));
        let value = Node::Object(IndexMap::from([
            property("Protocol", format!("{}:", url.scheme())),
            property("Username", url.username().into()),
            property("Password", url.password().unwrap_or_default().into()),
            property("Hostname", url.host_str().unwrap_or_default().into()),
            property(
                "Port",
                url.port().map(|port| port.to_string()).unwrap_or_default(),
            ),
            property("Path", url.path().into()),
            property(
                "Params",
                url.query()
                    .map(|query| format!("?{query}"))
                    .unwrap_or_default(),
            ),
            ("ParamObject".into(), Node::Object(params)),
        ]));
        return Ok(("JSON", value));
    }
    Err(invalid("Unable to identify the input format"))
}

fn json_pretty(value: &Node) -> Result<String> {
    let mut output = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut output, formatter);
    value.serialize(&mut serializer).map_err(invalid)?;
    String::from_utf8(output).map_err(invalid)
}

fn sort(value: &mut Node, descending: bool) {
    match value {
        Node::Object(map) => {
            for child in map.values_mut() {
                sort(child, descending);
            }
            map.sort_by(|left, _, right, _| {
                match (javascript_index(left), javascript_index(right)) {
                    (Some(left), Some(right)) => left.cmp(&right),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) if descending => right.cmp(left),
                    (None, None) => left.cmp(right),
                }
            });
        }
        Node::Array(items) => items.iter_mut().for_each(|item| sort(item, descending)),
        _ => {}
    }
}

fn javascript_index(key: &str) -> Option<u32> {
    if key == "0" {
        return Some(0);
    }
    if key.is_empty() || key.starts_with('0') || !key.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    key.parse::<u32>().ok().filter(|index| *index < u32::MAX)
}

fn xml_node(node: roxmltree::Node<'_, '_>) -> Node {
    let mut values = IndexMap::new();
    for attribute in node.attributes() {
        values.insert(
            format!("-{}", attribute.name()),
            Node::String(attribute.value().into()),
        );
    }
    let children: Vec<_> = node.children().filter(|child| child.is_element()).collect();
    let text = node
        .children()
        .filter_map(|child| child.is_text().then(|| child.text()).flatten())
        .collect::<String>();
    if children.is_empty() && values.is_empty() {
        return Node::String(text);
    }
    for child in children {
        let name = child.tag_name().name().to_owned();
        let value = xml_node(child);
        if let Some(existing) = values.get_mut(&name) {
            match existing {
                Node::Array(array) => array.push(value),
                _ => *existing = Node::Array(vec![std::mem::replace(existing, Node::Null), value]),
            }
        } else {
            values.insert(name, value);
        }
    }
    if !text.trim().is_empty() {
        values.insert("#text".into(), Node::String(text));
    }
    Node::Object(values)
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn scalar(value: &Node) -> String {
    match value {
        Node::Null => String::new(),
        Node::String(text) => text.clone(),
        _ => serde_json::to_string(value).unwrap_or_default(),
    }
}

fn xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|ch| ch.is_alphabetic() || ch == '_')
        && chars.all(|ch| ch.is_alphanumeric() || matches!(ch, '-' | '_' | '.' | ':'))
}

fn xml_element(name: &str, value: &Node, depth: usize, output: &mut String) -> Result<()> {
    if !xml_name(name) {
        return Err(invalid("The value contains an invalid XML element name"));
    }
    if let Node::Array(items) = value {
        for item in items {
            xml_element(name, item, depth, output)?;
        }
        return Ok(());
    }
    let indent = "    ".repeat(depth);
    output.push_str(&format!("{indent}<{name}"));
    if let Node::Object(map) = value {
        for (key, child) in map.iter().filter(|(key, _)| key.starts_with('-')) {
            let key = &key[1..];
            if !xml_name(key) {
                return Err(invalid("Invalid XML attribute name"));
            }
            output.push_str(&format!(" {key}=\"{}\"", xml_escape(&scalar(child))));
        }
        let has_elements = map
            .keys()
            .any(|key| !key.starts_with('-') && key != "#text");
        let text = map.get("#text").map(scalar).unwrap_or_default();
        if !has_elements && text.is_empty() {
            output.push_str(" />\n");
            return Ok(());
        }
        output.push('>');
        if !text.is_empty() {
            output.push_str(&xml_escape(&text));
        }
        if has_elements {
            output.push('\n');
            for (key, child) in map
                .iter()
                .filter(|(key, _)| !key.starts_with('-') && *key != "#text")
            {
                xml_element(key, child, depth + 1, output)?;
            }
            output.push_str(&indent);
        }
    } else {
        output.push('>');
        output.push_str(&xml_escape(&scalar(value)));
    }
    output.push_str(&format!("</{name}>\n"));
    Ok(())
}

fn render_xml(data: &Node) -> Result<String> {
    let mut output = "<?xml version=\"1.0\" encoding=\"UTF-8\" ?>\n".to_owned();
    if let Node::Object(map) = data {
        for (key, value) in map {
            xml_element(key, value, 0, &mut output)?;
        }
    } else if let Node::Array(items) = data {
        output.push_str("<a>\n");
        for item in items {
            xml_element("e", item, 1, &mut output)?;
        }
        output.push_str("</a>\n");
    } else {
        xml_element("value", data, 0, &mut output)?;
    }
    Ok(output)
}

fn typescript_type(value: &Node, name: &str, definitions: &mut Vec<String>) -> String {
    match value {
        Node::Null => "null".into(),
        Node::Bool(_) => "boolean".into(),
        Node::Signed(_) | Node::Unsigned(_) | Node::Float(_) => "number".into(),
        Node::String(_) => "string".into(),
        Node::Object(map) => {
            let fields = map
                .iter()
                .map(|(key, child)| {
                    format!(
                        "    {}: {};",
                        if key
                            .chars()
                            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
                        {
                            key.clone()
                        } else {
                            serde_json::to_string(key).unwrap_or_default()
                        },
                        typescript_type(child, &type_name_for_key(key), definitions)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            definitions.push(format!("interface {name} {{\n{fields}\n}}"));
            name.to_owned()
        }
        Node::Array(items) => format!(
            "{}[]",
            items
                .first()
                .map(|item| typescript_type(item, name, definitions))
                .unwrap_or_else(|| "any".into())
        ),
    }
}

fn typescript(data: &Node) -> String {
    let mut definitions = Vec::new();
    let root = match data {
        Node::Object(_) => {
            typescript_type(data, "RootObject", &mut definitions);
            String::new()
        }
        _ => format!(
            "type RootObject = {};",
            typescript_type(data, "RootObject", &mut definitions)
        ),
    };
    definitions.reverse();
    if !root.is_empty() {
        definitions.push(root);
    }
    definitions.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn convert_text(text: &str, target: &str, sort: &str) -> Output {
        convert(Input {
            text: text.into(),
            target: target.into(),
            sort: sort.into(),
        })
        .unwrap()
    }

    #[test]
    fn json5_defaults_and_nested_order() {
        let text = "{ z: 0, a: {z: false, b: '雪'}, list: [2, 1], }";
        let result = convert_text(text, "json", "asc");
        assert_eq!(result.detected, "JSON");
        assert!(result.text.find("\"a\"").unwrap() < result.text.find("\"z\"").unwrap());
        assert!(result.text.contains("\"b\": \"雪\""));
        let result = convert_text(text, "json-minify", "desc");
        assert_eq!(
            result.text,
            r#"{"z":0,"list":[2,1],"a":{"z":false,"b":"雪"}}"#
        );
        assert_eq!(convert_text("false", "json", "none").text, "false");
        assert!(
            convert(Input {
                text: "".into(),
                target: "json".into(),
                sort: "none".into()
            })
            .is_err()
        );
    }

    #[test]
    fn sorting_matches_javascript_integer_key_enumeration() {
        let text = r#"{"10":10,"2":2,"z":1,"a":2,"nested":{"11":11,"3":3,"b":1,"a":2},"items":[{"10":10,"2":2,"y":1,"x":2}]}"#;
        let ascending = convert_text(text, "json-minify", "asc");
        assert_eq!(
            ascending.text,
            r#"{"2":2,"10":10,"a":2,"items":[{"2":2,"10":10,"x":2,"y":1}],"nested":{"3":3,"11":11,"a":2,"b":1},"z":1}"#
        );

        let descending = convert_text(text, "json-minify", "desc");
        assert_eq!(
            descending.text,
            r#"{"2":2,"10":10,"z":1,"nested":{"3":3,"11":11,"b":1,"a":2},"items":[{"2":2,"10":10,"y":1,"x":2}],"a":2}"#
        );
    }

    #[test]
    fn supports_php_input_and_every_original_generator_target() {
        let php =
            "<?php return array('name' => 'FlyEnv', 'items' => array(1, 2), 'enabled' => true);";
        let parsed = convert_text(php, "json-minify", "none");
        assert_eq!(parsed.detected, "PHP");
        assert_eq!(
            parsed.text,
            r#"{"name":"FlyEnv","items":[1,2],"enabled":true}"#
        );
        assert!(convert_text(php, "php", "none").text.starts_with("<?php"));

        let data = r#"{"id":7,"name":"雪","active":true,"nested":{"ready":true},"items":[{"key":"a","score":1.5}]}"#;
        let cases = [
            ("js", "javascript", "name:"),
            ("ts", "typescript", "interface RootObject"),
            ("php", "php", "array("),
            ("goStruct", "go", "type AutoGenerated struct"),
            ("goBson", "go", "bson.M{"),
            ("rustSerde", "rust", "Serialize, Deserialize"),
            ("Java", "java", "public class Root"),
            ("Kotlin", "kotlin", "data class Root"),
            ("MySQL", "mysql", "CREATE TABLE"),
            ("JSDoc", "javascript", "@property"),
            ("yaml", "yaml", "id:"),
            ("xml", "xml", "<id>"),
            ("plist", "xml", "<plist"),
            ("toml", "toml", "id ="),
        ];
        for (target, language, marker) in cases {
            let output = convert_text(data, target, "none");
            assert_eq!(output.language, language, "target {target}");
            assert!(
                output.text.contains(marker),
                "target {target}: {}",
                output.text
            );
        }
        assert_eq!(convert_text(data, "json-minify", "none").text, data);
        assert!(
            convert_text(data, "goStruct", "none")
                .text
                .contains("Items []Items `json:\"items\"`")
        );
        assert!(
            convert_text(data, "goStruct", "none")
                .text
                .contains("Score float64")
        );
        assert!(
            convert_text(data, "rustSerde", "none")
                .text
                .contains("rename_all = \"camelCase\"")
        );
        assert!(
            convert_text(data, "rustSerde", "none")
                .text
                .contains("pub items: Vec<Item>")
        );
        assert!(
            convert_text(data, "Java", "none")
                .text
                .contains("List<Item> items;")
        );
        assert!(
            convert_text(data, "Java", "none")
                .text
                .contains("setScore(Double score)")
        );
        assert!(
            convert_text(data, "Kotlin", "none")
                .text
                .contains("data class Item")
        );
        assert!(
            convert_text(data, "MySQL", "none")
                .text
                .contains("CREATE TABLE generic_items")
        );
        assert!(
            convert_text(data, "MySQL", "none")
                .text
                .contains("FOREIGN KEY (generic_id) REFERENCES generic(id)")
        );
        assert!(
            convert_text(data, "MySQL", "none")
                .text
                .contains("score INT")
        );
        assert!(
            convert_text(data, "JSDoc", "none")
                .text
                .contains("items.score")
        );
        assert!(
            convert_text(data, "JSDoc", "none")
                .text
                .contains("object[]")
        );
        let generated = [
            (
                "ts",
                "interface RootObject",
                "items: Item[]",
                "score: number",
            ),
            (
                "goStruct",
                "type AutoGenerated struct",
                "Items []Items `json:\"items\"`",
                "Score float64",
            ),
            ("goBson", "bson.M{", "\"items\": bson.A{", "\"score\": 1.5"),
            (
                "Java",
                "public class Root",
                "private List<Item> items;",
                "setScore(Double score)",
            ),
            (
                "Kotlin",
                "data class Root(",
                "val items: List<Item>",
                "val score: Double",
            ),
            (
                "rustSerde",
                "#[serde(rename_all = \"camelCase\")]",
                "pub items: Vec<Item>",
                "pub score: f64",
            ),
            (
                "MySQL",
                "CREATE TABLE generic_items",
                "FOREIGN KEY (generic_id) REFERENCES generic(id)",
                "score INT",
            ),
            (
                "JSDoc",
                "@typedef {object} json",
                "@property {object[]} items",
                "@property {number} items.score",
            ),
        ];
        for (target, first, second, third) in generated {
            let output = convert_text(data, target, "none");
            for signature in [first, second, third] {
                assert!(
                    output.text.contains(signature),
                    "target {target} missed `{signature}`:\n{}",
                    output.text
                );
            }
        }
        let mixed = convert_text(
            r#"{"items":[{"first":"value"},{"second":true}]}"#,
            "goStruct",
            "none",
        );
        assert!(
            mixed
                .text
                .contains("First string `json:\"first,omitempty\"`")
        );
        assert!(
            mixed
                .text
                .contains("Second bool `json:\"second,omitempty\"`")
        );
    }

    #[test]
    fn parses_yaml_toml_xml_plist_and_url() {
        assert_eq!(
            convert_text("x:\n  - true\n  - false\n", "json-minify", "none").text,
            r#"{"x":[true,false]}"#
        );
        assert_eq!(
            convert_text("x = 12\n", "json-minify", "none").text,
            r#"{"x":12}"#
        );
        assert_eq!(
            convert_text(
                "<root flag=\"yes\"><x>A</x><x>B</x></root>",
                "json-minify",
                "none"
            )
            .text,
            r#"{"root":{"-flag":"yes","x":["A","B"]}}"#
        );
        let plist = r#"<?xml version="1.0"?><plist version="1.0"><dict><key>x</key><integer>1</integer></dict></plist>"#;
        assert_eq!(
            convert_text(plist, "json-minify", "none").text,
            r#"{"x":1}"#
        );
        let url = convert_text("https://example.test/p?a=one&a=two", "json-minify", "none");
        assert!(url.text.contains(r#""ParamObject":{"a":"two"}"#));
    }

    #[test]
    fn same_format_targets_run_their_formatters() {
        let php = "<?php return array('items'=>array(1,2), 'name'=>'FlyEnv');";
        let php_output = convert_text(php, "php", "none");
        assert_eq!(php_output.detected, "PHP");
        assert_ne!(php_output.text, php);
        assert!(php_output.text.starts_with("<?php\n"));
        assert_eq!(
            convert_text(&php_output.text, "json-minify", "none").text,
            r#"{"items":[1,2],"name":"FlyEnv"}"#
        );

        let yaml = "name:    FlyEnv\nitems:\n - 1\n - 2\n";
        let yaml_output = convert_text(yaml, "yaml", "none");
        assert_eq!(yaml_output.detected, "YAML");
        assert_ne!(yaml_output.text, yaml);
        assert_eq!(
            convert_text(&yaml_output.text, "json-minify", "none").text,
            r#"{"name":"FlyEnv","items":[1,2]}"#
        );

        let xml = "<root flag=\"yes\"><item>A</item><item>B</item></root>";
        let xml_output = convert_text(xml, "xml", "none");
        assert_eq!(xml_output.detected, "XML");
        assert_ne!(xml_output.text, xml);
        assert!(xml_output.text.starts_with("<?xml"));
        assert_eq!(
            convert_text(&xml_output.text, "json-minify", "none").text,
            r#"{"root":{"-flag":"yes","item":["A","B"]}}"#
        );

        let plist = r#"<?xml version="1.0"?><plist version="1.0"><dict><key>name</key><string>FlyEnv</string><key>items</key><array><integer>1</integer><integer>2</integer></array></dict></plist>"#;
        let plist_output = convert_text(plist, "plist", "none");
        assert_eq!(plist_output.detected, "PList");
        assert_ne!(plist_output.text, plist);
        assert!(plist_output.text.contains("<dict>"));
        assert_eq!(
            convert_text(&plist_output.text, "json-minify", "none").text,
            r#"{"name":"FlyEnv","items":[1,2]}"#
        );
    }
}

struct PhpReader<'a> {
    source: &'a str,
    offset: usize,
}

impl<'a> PhpReader<'a> {
    fn new(source: &'a str) -> Self {
        Self { source, offset: 0 }
    }

    fn rest(&self) -> &'a str {
        &self.source[self.offset..]
    }

    fn skip_space(&mut self) -> std::result::Result<(), ()> {
        loop {
            let rest = self.rest();
            let whitespace = rest
                .chars()
                .take_while(|ch| ch.is_whitespace())
                .map(char::len_utf8)
                .sum::<usize>();
            self.offset += whitespace;
            if self.rest().starts_with("//") {
                self.offset += self.rest().find('\n').unwrap_or(self.rest().len());
            } else if self.rest().starts_with('#') {
                self.offset += self.rest().find('\n').unwrap_or(self.rest().len());
            } else if self.rest().starts_with("/*") {
                let end = self.rest().find("*/").ok_or(()).map(|index| index + 2)?;
                self.offset += end;
            } else {
                return Ok(());
            }
        }
    }

    fn take(&mut self, token: &str) -> bool {
        if self.skip_space().is_err() {
            return false;
        }
        if self.rest().starts_with(token) {
            self.offset += token.len();
            true
        } else {
            false
        }
    }

    fn string(&mut self) -> std::result::Result<String, ()> {
        self.skip_space()?;
        let quote = self
            .rest()
            .chars()
            .next()
            .filter(|ch| matches!(ch, '\'' | '"'))
            .ok_or(())?;
        self.offset += quote.len_utf8();
        let mut value = String::new();
        while let Some(ch) = self.rest().chars().next() {
            self.offset += ch.len_utf8();
            if ch == quote {
                return Ok(value);
            }
            if ch == '\\' {
                let escaped = self.rest().chars().next().ok_or(())?;
                self.offset += escaped.len_utf8();
                value.push(match escaped {
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    other => other,
                });
            } else {
                value.push(ch);
            }
        }
        Err(())
    }

    fn value(&mut self) -> std::result::Result<Node, ()> {
        self.skip_space()?;
        if self.take("array") {
            if !self.take("(") {
                return Err(());
            }
            return self.array(")");
        }
        if self.take("[") {
            return self.array("]");
        }
        if self.rest().starts_with('\'') || self.rest().starts_with('"') {
            return Ok(Node::String(self.string()?));
        }
        for (literal, value) in [("true", Node::Bool(true)), ("false", Node::Bool(false))] {
            if self
                .rest()
                .get(..literal.len())
                .is_some_and(|found| found.eq_ignore_ascii_case(literal))
                && self
                    .rest()
                    .as_bytes()
                    .get(literal.len())
                    .is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
            {
                self.offset += literal.len();
                return Ok(value);
            }
        }
        let rest = self.rest();
        let length = rest
            .chars()
            .take_while(|ch| ch.is_ascii_digit() || matches!(ch, '-' | '+'))
            .map(char::len_utf8)
            .sum::<usize>();
        if length == 0 {
            return Err(());
        }
        let value = rest[..length].parse::<i64>().map_err(|_| ())?;
        self.offset += length;
        Ok(Node::Signed(value))
    }

    fn array(&mut self, close: &str) -> std::result::Result<Node, ()> {
        let mut entries = Vec::new();
        loop {
            self.skip_space()?;
            if self.take(close) {
                break;
            }
            if self.rest().starts_with("<?php") {
                self.offset += 5;
                continue;
            }
            let first = self.value()?;
            self.skip_space()?;
            if self.take("=>") {
                let value = self.value()?;
                entries.push((Some(first), value));
            } else {
                entries.push((None, first));
            }
            if self.take(",") {
                continue;
            }
            if self.take(close) {
                break;
            }
            return Err(());
        }
        let all_keyed = !entries.is_empty() && entries.iter().all(|(key, _)| key.is_some());
        if all_keyed {
            let mut object = IndexMap::new();
            for (key, value) in entries {
                object.insert(php_key(key.ok_or(())?)?, value);
            }
            Ok(Node::Object(object))
        } else {
            let items = entries
                .into_iter()
                .map(|(key, value)| match key {
                    Some(key) => Ok(Node::Object(IndexMap::from([(php_key(key)?, value)]))),
                    None => Ok(value),
                })
                .collect::<std::result::Result<Vec<_>, ()>>()?;
            Ok(Node::Array(items))
        }
    }
}

fn php_key(value: Node) -> std::result::Result<String, ()> {
    match value {
        Node::String(value) => Ok(value),
        Node::Signed(value) => Ok(value.to_string()),
        Node::Unsigned(value) => Ok(value.to_string()),
        Node::Bool(value) => Ok(if value { "1" } else { "0" }.into()),
        _ => Err(()),
    }
}

fn parse_php(text: &str) -> std::result::Result<Node, ()> {
    let mut source = text.trim();
    if let Some(rest) = source.strip_prefix("<?php") {
        source = rest.trim();
    }
    if let Some(rest) = source.strip_suffix("?>") {
        source = rest.trim();
    }
    if let Some(rest) = source.strip_prefix("return ") {
        source = rest.trim();
    }
    if let Some(rest) = source.strip_suffix(';') {
        source = rest.trim();
    }
    let mut parser = PhpReader::new(source);
    let value = parser.value()?;
    parser.skip_space()?;
    if parser.offset == parser.source.len() {
        Ok(value)
    } else {
        Err(())
    }
}

fn php_output(value: &Node) -> String {
    format!("<?php\n{}", php_value(value, 0))
}

fn php_value(value: &Node, depth: usize) -> String {
    match value {
        Node::Object(map) => {
            let rows = map
                .iter()
                .map(|(key, value)| {
                    format!(
                        "{}{} => {}",
                        "    ".repeat(depth + 1),
                        serde_json::to_string(key).unwrap_or_default(),
                        php_value(value, depth + 1)
                    )
                })
                .collect::<Vec<_>>();
            format!("array(\n{}\n{})", rows.join(",\n"), "    ".repeat(depth))
        }
        Node::Array(items) => {
            let rows = items
                .iter()
                .map(|value| {
                    format!(
                        "{}{}",
                        "    ".repeat(depth + 1),
                        php_value(value, depth + 1)
                    )
                })
                .collect::<Vec<_>>();
            format!("array(\n{}\n{})", rows.join(",\n"), "    ".repeat(depth))
        }
        Node::String(value) => serde_json::to_string(value).unwrap_or_default(),
        Node::Null => "null".into(),
        Node::Bool(value) => value.to_string(),
        _ => scalar(value),
    }
}

fn identifier(value: &str) -> String {
    let mut result = String::new();
    let mut uppercase = true;
    for ch in value.chars() {
        if ch.is_alphanumeric() || ch == '_' {
            if result.is_empty() && ch.is_ascii_digit() {
                result.push('_');
            }
            if uppercase {
                result.extend(ch.to_uppercase());
            } else {
                result.push(ch);
            }
            uppercase = false;
        } else {
            uppercase = true;
        }
    }
    if result.is_empty() {
        "Field".into()
    } else {
        result
    }
}

fn type_name_for_key(key: &str) -> String {
    let mut name = identifier(key);
    if name.len() > 1 && name.ends_with('s') {
        name.pop();
    }
    name
}

fn javascript_value(value: &Node, depth: usize) -> String {
    match value {
        Node::Object(map) if !map.is_empty() => {
            let rows =
                map.iter()
                    .map(|(key, value)| {
                        let key =
                            if key.chars().next().is_some_and(|ch| {
                                ch.is_ascii_alphabetic() || ch == '_' || ch == '$'
                            }) && key
                                .chars()
                                .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '$')
                            {
                                key.clone()
                            } else {
                                serde_json::to_string(key).unwrap_or_default()
                            };
                        format!(
                            "{}{}: {}",
                            "    ".repeat(depth + 1),
                            key,
                            javascript_value(value, depth + 1)
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",\n");
            format!("{{\n{rows}\n{}}}", "    ".repeat(depth))
        }
        Node::Array(items) if !items.is_empty() => {
            let rows = items
                .iter()
                .map(|value| {
                    format!(
                        "{}{}",
                        "    ".repeat(depth + 1),
                        javascript_value(value, depth + 1)
                    )
                })
                .collect::<Vec<_>>()
                .join(",\n");
            format!("[\n{rows}\n{}]", "    ".repeat(depth))
        }
        Node::Object(_) => "{}".into(),
        Node::Array(_) => "[]".into(),
        Node::String(value) => serde_json::to_string(value).unwrap_or_default(),
        _ => serde_json::to_string(value).unwrap_or_default(),
    }
}

fn go_type(value: &Node, name: &str, definitions: &mut Vec<String>) -> String {
    go_type_with_optional(value, name, definitions, &[])
}

fn go_type_with_optional(
    value: &Node,
    name: &str,
    definitions: &mut Vec<String>,
    optional_fields: &[String],
) -> String {
    match value {
        Node::Null => "interface{}".into(),
        Node::Bool(_) => "bool".into(),
        Node::Signed(_) => "int64".into(),
        Node::Unsigned(_) => "uint64".into(),
        Node::Float(_) => "float64".into(),
        Node::String(_) => "string".into(),
        Node::Object(map) => {
            let mut fields = Vec::new();
            for (key, child) in map {
                let field = identifier(key);
                let field_type = go_type(child, &field, definitions);
                let tag_suffix = if optional_fields.contains(key) {
                    ",omitempty"
                } else {
                    ""
                };
                fields.push(format!(
                    "\t{field} {field_type} `json:\"{key}{tag_suffix}\"`"
                ));
            }
            definitions.push(format!("type {name} struct {{\n{}\n}}", fields.join("\n")));
            name.to_owned()
        }
        Node::Array(items) => {
            if !items.is_empty() && items.iter().all(|item| matches!(item, Node::Object(_))) {
                let objects = items
                    .iter()
                    .filter_map(|item| match item {
                        Node::Object(map) => Some(map),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                let mut fields = IndexMap::<String, Vec<&Node>>::new();
                for object in &objects {
                    for (key, value) in *object {
                        fields.entry(key.clone()).or_default().push(value);
                    }
                }
                let mut optional = Vec::new();
                let mut merged = IndexMap::new();
                for (key, values) in fields {
                    if values.len() != objects.len() {
                        optional.push(key.clone());
                    }
                    merged.insert(key, merge_go_values(&values));
                }
                let object = Node::Object(merged);
                let result = go_type_with_optional(&object, name, definitions, &optional);
                format!("[]{result}")
            } else {
                items
                    .first()
                    .map(|item| format!("[]{}", go_type(item, name, definitions)))
                    .unwrap_or_else(|| "[]interface{}".into())
            }
        }
    }
}

fn merge_go_values(values: &[&Node]) -> Node {
    let Some(first) = values.first() else {
        return Node::Null;
    };
    match first {
        Node::Object(_) => {
            let mut merged = IndexMap::<String, Vec<&Node>>::new();
            for value in values {
                if let Node::Object(map) = value {
                    for (key, child) in map {
                        merged.entry(key.clone()).or_default().push(child);
                    }
                }
            }
            Node::Object(
                merged
                    .into_iter()
                    .map(|(key, children)| (key, merge_go_values(&children)))
                    .collect(),
            )
        }
        Node::Signed(_) | Node::Unsigned(_) | Node::Float(_) => {
            if values.iter().any(|value| matches!(value, Node::Float(_))) {
                Node::Float(0.0)
            } else if values.iter().any(|value| matches!(value, Node::Signed(_))) {
                Node::Signed(0)
            } else {
                Node::Unsigned(0)
            }
        }
        _ if values
            .iter()
            .all(|value| std::mem::discriminant(*value) == std::mem::discriminant(*first)) =>
        {
            (*first).clone()
        }
        _ => Node::Null,
    }
}

fn go_struct(data: &Node, _bson: bool) -> String {
    let mut definitions = Vec::new();
    let result = go_type(data, "AutoGenerated", &mut definitions);
    definitions.reverse();
    if definitions.is_empty() {
        format!("type AutoGenerated = {result}")
    } else {
        definitions.join("\n\n")
    }
}

fn go_bson(data: &Node) -> String {
    let serialized = serde_json::to_string_pretty(data).unwrap_or_default();
    let mut output = serialized
        .replace('{', "bson.M{")
        .replace('[', "bson.A{")
        .replace(']', "}");
    output = output
        .lines()
        .map(|line| {
            let trimmed = line.trim_end();
            let last = trimmed.chars().last();
            if trimmed.ends_with('}') && !trimmed.ends_with("bson.M{") {
                format!("{trimmed},")
            } else if last == Some('"')
                || last.is_some_and(|ch| ch.is_ascii_digit())
                || trimmed.ends_with("true")
                || trimmed.ends_with("false")
                || trimmed.ends_with("null")
            {
                format!("{trimmed},")
            } else {
                trimmed.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    output
}

fn rust_field_type(value: &Node, name: &str, definitions: &mut Vec<String>) -> String {
    match value {
        Node::Null => "Option<serde_json::Value>".into(),
        Node::Bool(_) => "bool".into(),
        Node::Signed(_) => "i64".into(),
        Node::Unsigned(_) => "u64".into(),
        Node::Float(_) => "f64".into(),
        Node::String(_) => "String".into(),
        Node::Object(map) => {
            let mut fields = Vec::new();
            for (key, child) in map {
                let child_name = type_name_for_key(key);
                fields.push(format!(
                    "    #[serde(rename = {})]\n    pub {}: {},",
                    serde_json::to_string(key).unwrap_or_default(),
                    identifier(key).to_lowercase(),
                    rust_field_type(child, &child_name, definitions)
                ));
            }
            let attr = if name == "Root" {
                "\n#[serde(rename_all = \"camelCase\")]"
            } else {
                ""
            };
            definitions.push(format!(
                "#[derive(Debug, Serialize, Deserialize)]{attr}\npub struct {name} {{\n{}\n}}",
                fields.join("\n")
            ));
            name.to_owned()
        }
        Node::Array(items) => format!(
            "Vec<{}>",
            items
                .first()
                .map(|item| rust_field_type(item, name, definitions))
                .unwrap_or_else(|| "serde_json::Value".into())
        ),
    }
}

fn rust_serde(data: &Node) -> String {
    let mut definitions = Vec::new();
    rust_field_type(data, "Root", &mut definitions);
    definitions.reverse();
    format!(
        "use serde::{{Deserialize, Serialize}};\n\n{}",
        definitions.join("\n\n")
    )
}

fn kotlin_field_type(value: &Node, name: &str, definitions: &mut Vec<String>) -> String {
    match value {
        Node::Null => "Any?".into(),
        Node::Bool(_) => "Boolean".into(),
        Node::Signed(_) | Node::Unsigned(_) => "Long".into(),
        Node::Float(_) => "Double".into(),
        Node::String(_) => "String".into(),
        Node::Object(map) => {
            let fields = map
                .iter()
                .map(|(key, child)| {
                    format!(
                        "    val {}: {}",
                        identifier(key).to_lowercase(),
                        kotlin_field_type(child, &type_name_for_key(key), definitions)
                    )
                })
                .collect::<Vec<_>>()
                .join(",\n");
            definitions.push(format!("data class {name}(\n{fields}\n)"));
            name.to_owned()
        }
        Node::Array(items) => format!(
            "List<{}>",
            items
                .first()
                .map(|item| kotlin_field_type(item, name, definitions))
                .unwrap_or_else(|| "Any?".into())
        ),
    }
}

fn kotlin_class(data: &Node) -> String {
    let mut definitions = Vec::new();
    let root = if let Node::Object(map) = data {
        let fields = map
            .iter()
            .map(|(key, value)| {
                format!(
                    "    val {}: {}",
                    identifier(key).to_lowercase(),
                    kotlin_field_type(value, &type_name_for_key(key), &mut definitions)
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        format!("data class Root(\n{fields}\n)")
    } else {
        format!(
            "typealias Root = {}",
            match data {
                Node::Bool(_) => "Boolean",
                Node::Signed(_) | Node::Unsigned(_) => "Long",
                Node::Float(_) => "Double",
                Node::String(_) => "String",
                _ => "Any?",
            }
        )
    };
    definitions.reverse();
    definitions.push(root);
    definitions.join("\n\n")
}

fn java_field_type(value: &Node, name: &str, definitions: &mut Vec<String>) -> String {
    match value {
        Node::Null => "Object".into(),
        Node::Bool(_) => "Boolean".into(),
        Node::Signed(_) | Node::Unsigned(_) => "Long".into(),
        Node::Float(_) => "Double".into(),
        Node::String(_) => "String".into(),
        Node::Object(map) => {
            let mut fields = Vec::new();
            for (key, child) in map {
                fields.push(java_property(key, child, definitions));
            }
            definitions.push(format!(
                "public static class {name} {{\n{}\n}}",
                fields.join("\n")
            ));
            name.to_owned()
        }
        Node::Array(items) => format!(
            "List<{}>",
            items
                .first()
                .map(|item| java_field_type(item, name, definitions))
                .unwrap_or_else(|| "Object".into())
        ),
    }
}

fn java_property(key: &str, value: &Node, definitions: &mut Vec<String>) -> String {
    let field = identifier(key).to_lowercase();
    let ty = java_field_type(value, &type_name_for_key(key), definitions);
    let title = identifier(key);
    format!(
        "    private {ty} {field};\n    public {ty} get{title}() {{ return this.{field}; }}\n    public void set{title}({ty} {field}) {{ this.{field} = {field}; }}"
    )
}

fn java_class(data: &Node) -> String {
    let mut definitions = Vec::new();
    let mut fields = Vec::new();
    if let Node::Object(map) = data {
        for (key, value) in map {
            fields.push(java_property(key, value, &mut definitions));
        }
    } else {
        fields.push("    private Object value;".into());
    }
    definitions.reverse();
    definitions.push(format!("public class Root {{\n{}\n}}", fields.join("\n")));
    definitions.join("\n\n")
}

fn mysql_type(value: &Node) -> &'static str {
    match value {
        Node::Bool(_) => "BOOLEAN",
        Node::Signed(_) | Node::Unsigned(_) | Node::Float(_) => "INT",
        Node::String(_) => "TEXT",
        Node::Null | Node::Object(_) | Node::Array(_) => "TEXT",
    }
}

fn mysql_table(name: &str, data: &Node, parent: Option<(&str, &str, &'static str)>) -> Vec<String> {
    let Node::Object(map) = data else {
        return vec![format!(
            "CREATE TABLE {name} (\n  value {}\n);",
            mysql_type(data)
        )];
    };
    let mut rows = vec![format!("CREATE TABLE {name} (")];
    if let Some((parent_name, parent_id, parent_type)) = parent {
        rows.push(format!("  {parent_name}_{parent_id} {parent_type},"));
    }
    let id = map
        .keys()
        .find(|key| {
            let lowered = key.to_lowercase();
            lowered == "id" || lowered.contains("_id")
        })
        .cloned();
    let id_name = id.clone().unwrap_or_else(|| "id".into());
    let id_type = id
        .as_ref()
        .map(|key| mysql_type(&map[key]))
        .unwrap_or_else(|| parent.map(|value| value.2).unwrap_or("TEXT"));
    if id.is_none() {
        rows.push(format!("  id {id_type},"));
    }
    let mut children = Vec::new();
    for (key, value) in map {
        match value {
            Node::Object(_) => children.extend(mysql_table(
                &format!("{name}_{key}"),
                value,
                Some((name, &id_name, id_type)),
            )),
            Node::Array(items) => {
                let child = items.first().cloned().unwrap_or(Node::Null);
                let child_data = match child {
                    Node::Object(_) => child,
                    other => Node::Object(IndexMap::from([("value".into(), other)])),
                };
                children.extend(mysql_table(
                    &format!("{name}_{key}"),
                    &child_data,
                    Some((name, &id_name, id_type)),
                ));
            }
            _ => rows.push(format!("  {key} {},", mysql_type(value))),
        }
    }
    rows.push(format!("  PRIMARY KEY ({id_name}),"));
    if let Some((parent_name, parent_id, _)) = parent {
        rows.push(format!(
            "  FOREIGN KEY ({parent_name}_id) REFERENCES {parent_name}({parent_id}),"
        ));
    }
    if let Some(last) = rows.last_mut() {
        if last.ends_with(',') {
            last.pop();
        }
    }
    rows.push(");".into());
    rows.extend(children);
    rows
}

fn mysql_schema(data: &Node) -> String {
    mysql_table("generic", data, None).join("\n")
}

fn jsdoc(data: &Node) -> String {
    let mut properties: IndexMap<String, Vec<String>> = IndexMap::new();
    collect_jsdoc(data, "", &mut properties);
    let types = properties
        .iter()
        .map(|(key, kinds)| {
            let mut unique = Vec::new();
            for kind in kinds {
                if !unique.contains(kind) {
                    unique.push(kind.clone());
                }
            }
            format!(
                " * @property {{{}}} {}",
                unique.join("|"),
                if key.is_empty() { "json" } else { key }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("/** @typedef {{object}} json\n{types}\n */")
}

fn collect_jsdoc(value: &Node, path: &str, properties: &mut IndexMap<String, Vec<String>>) {
    match value {
        Node::Object(map) => {
            if !path.is_empty() {
                properties
                    .entry(path.into())
                    .or_default()
                    .push("object".into());
            }
            for (key, child) in map {
                let child_path = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                collect_jsdoc(child, &child_path, properties);
            }
        }
        Node::Array(items) => {
            let kinds = items
                .iter()
                .map(|item| {
                    if matches!(item, Node::Object(_)) {
                        "object[]".to_owned()
                    } else {
                        format!("{}[]", jsdoc_type(item))
                    }
                })
                .collect::<Vec<_>>();
            properties.entry(path.into()).or_default().extend(kinds);
            for item in items {
                match item {
                    Node::Object(map) => {
                        for (key, child) in map {
                            let child_path = if path.is_empty() {
                                key.clone()
                            } else {
                                format!("{path}.{key}")
                            };
                            collect_jsdoc(child, &child_path, properties);
                        }
                    }
                    Node::Array(_) => collect_jsdoc(item, path, properties),
                    _ => {}
                }
            }
        }
        _ => properties
            .entry(path.into())
            .or_default()
            .push(jsdoc_type(value)),
    }
}

fn jsdoc_type(value: &Node) -> String {
    match value {
        Node::Null => "null".into(),
        Node::Bool(_) => "boolean".into(),
        Node::Signed(_) | Node::Unsigned(_) | Node::Float(_) => "number".into(),
        Node::String(_) => "string".into(),
        Node::Object(_) => "object".into(),
        Node::Array(items) => format!(
            "{}[]",
            items.first().map(jsdoc_type).unwrap_or_else(|| "*".into())
        ),
    }
}
