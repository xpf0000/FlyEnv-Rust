//! Declaration-time checks shared by scans and installs. The tool registry
//! must still validate each invocation against its published schema.
use super::{invalid, Result};
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub(super) fn validate(root: &Value) -> Result<()> {
    if root.get("type").and_then(Value::as_str) != Some("object") {
        return Err(invalid("Plugin MCP inputSchema must describe an object"));
    }
    if serde_json::to_vec(root).map_or(true, |v| v.len() > 64 * 1024) {
        return Err(invalid("Plugin MCP inputSchema is too large"));
    }
    let mut compiler = Compiler {
        root,
        pending: vec![root],
        edges: HashMap::new(),
    };
    while let Some(target) = compiler.pending.pop() {
        if !compiler.edges.contains_key(&std::ptr::from_ref(target)) {
            compiler.visit(target, 0)?;
        }
    }
    compiler.reject_loops()
}

// Addresses are identity keys only. The immutable JSON tree owns every node.
type Node = *const Value;
struct Compiler<'a> {
    root: &'a Value,
    pending: Vec<&'a Value>,
    edges: HashMap<Node, Vec<Node>>,
}

impl<'a> Compiler<'a> {
    fn visit(&mut self, node: &'a Value, depth: u8) -> Result<()> {
        if depth > 32 {
            return Err(invalid("Plugin MCP inputSchema is too deep"));
        }
        let mut edges = Vec::new();
        if node.is_boolean() {
            return Ok(());
        }
        let schema = node
            .as_object()
            .ok_or_else(|| invalid("Invalid plugin MCP schema node"))?;
        if let Some(reference) = schema.get("$ref") {
            let target = reference
                .as_str()
                .and_then(|r| resolve(self.root, r))
                .ok_or_else(|| invalid("Unresolved or nonlocal plugin MCP schema reference"))?;
            edges.push(std::ptr::from_ref(target));
            self.pending.push(target);
        }
        keywords(node)?;
        for key in [
            "properties",
            "patternProperties",
            "$defs",
            "definitions",
            "dependencies",
        ] {
            let Some(map) = schema.get(key) else { continue };
            let children = map
                .as_object()
                .ok_or_else(|| invalid("Invalid plugin MCP schema properties"))?;
            for (name, child) in children {
                if key == "patternProperties" {
                    pattern(name)?
                }
                if key == "dependencies" {
                    if strings(child) {
                        continue;
                    }
                    edges.push(std::ptr::from_ref(child));
                }
                self.visit(child, depth + 1)?;
            }
        }
        for key in [
            "items",
            "additionalItems",
            "contains",
            "propertyNames",
            "additionalProperties",
            "not",
            "if",
            "then",
            "else",
        ] {
            if let Some(child) = schema.get(key) {
                if matches!(key, "not" | "if" | "then" | "else") {
                    edges.push(std::ptr::from_ref(child))
                }
                self.visit(child, depth + 1)?;
            }
        }
        for key in ["anyOf", "oneOf", "allOf", "prefixItems"] {
            let Some(values) = schema.get(key) else {
                continue;
            };
            let children = values
                .as_array()
                .filter(|a| !a.is_empty())
                .ok_or_else(|| invalid("Invalid plugin MCP schema alternatives"))?;
            for child in children {
                if key != "prefixItems" {
                    edges.push(std::ptr::from_ref(child))
                }
                self.visit(child, depth + 1)?;
            }
        }
        self.edges.insert(std::ptr::from_ref(node), edges);
        Ok(())
    }

    // Recursive properties/items descend into a smaller input and are valid.
    // A loop through only aliases or predicates would revalidate the very
    // same value forever. Use an explicit stack even for long alias chains.
    fn reject_loops(self) -> Result<()> {
        let mut done = HashSet::new();
        let mut visiting = HashSet::new();
        let mut stack = Vec::new();
        for &start in self.edges.keys() {
            stack.push((start, false));
            while let Some((current, exit)) = stack.pop() {
                if exit {
                    visiting.remove(&current);
                    done.insert(current);
                } else if !done.contains(&current) {
                    if !visiting.insert(current) {
                        return Err(invalid("Cyclic plugin MCP schema reference"));
                    }
                    stack.push((current, true));
                    if let Some(targets) = self.edges.get(&current) {
                        stack.extend(targets.iter().map(|&target| (target, false)));
                    }
                }
            }
        }
        Ok(())
    }
}

fn strings(v: &Value) -> bool {
    v.as_array()
        .is_some_and(|items| items.iter().all(Value::is_string))
}

fn pattern(source: &str) -> Result<()> {
    Regex::new(source)
        .map(|_| ())
        .map_err(|_| invalid("Invalid or unsupported plugin MCP schema pattern"))
}

fn keywords(node: &Value) -> Result<()> {
    let supported = |t: &Value| {
        matches!(
            t.as_str(),
            Some("object" | "array" | "string" | "number" | "integer" | "boolean" | "null")
        )
    };
    if node
        .get("type")
        .is_some_and(|t| !supported(t) && !t.as_array().is_some_and(|a| a.iter().all(supported)))
    {
        return Err(invalid("Invalid plugin MCP schema type"));
    }
    if node.get("required").is_some_and(|v| !strings(v))
        || node
            .get("enum")
            .is_some_and(|v| !v.as_array().is_some_and(|a| !a.is_empty()))
        || node.get("uniqueItems").is_some_and(|v| !v.is_boolean())
        || node.get("format").is_some_and(|v| !v.is_string())
        || node
            .get("nullable")
            .is_some_and(|v| !v.is_boolean() || node.get("type").is_none())
    {
        return Err(invalid("Invalid plugin MCP schema keyword"));
    }
    for key in [
        "minLength",
        "maxLength",
        "minItems",
        "maxItems",
        "minProperties",
        "maxProperties",
    ] {
        if node.get(key).is_some_and(|v| {
            !v.as_f64()
                .is_some_and(|n| n.fract() == 0.0 && (0.0..=9_007_199_254_740_991.0).contains(&n))
        }) {
            return Err(invalid("Invalid plugin MCP schema limit"));
        }
    }
    for key in [
        "minimum",
        "maximum",
        "exclusiveMinimum",
        "exclusiveMaximum",
        "multipleOf",
    ] {
        if node
            .get(key)
            .is_some_and(|v| !v.as_f64().is_some_and(f64::is_finite))
        {
            return Err(invalid("Invalid plugin MCP schema number"));
        }
    }
    if let Some(value) = node.get("pattern") {
        pattern(
            value
                .as_str()
                .ok_or_else(|| invalid("Invalid plugin MCP schema pattern"))?,
        )?;
    }
    Ok(())
}

// Ajv splits the fragment on '/' before decoding the individual keys.
// Percent escapes and JSON pointer escapes are separate, ordered operations.
fn resolve<'a>(mut node: &'a Value, reference: &str) -> Option<&'a Value> {
    for part in reference.strip_prefix("#/")?.split('/') {
        let mut bytes = Vec::with_capacity(part.len());
        let mut iter = part.bytes();
        while let Some(b) = iter.next() {
            bytes.push(if b == b'%' {
                let high = (iter.next()? as char).to_digit(16)?;
                let low = (iter.next()? as char).to_digit(16)?;
                (high * 16 + low) as u8
            } else {
                b
            });
        }
        let key = std::str::from_utf8(&bytes)
            .ok()?
            .replace("~1", "/")
            .replace("~0", "~");
        node = if let Some(list) = node.as_array() {
            let index = key.parse::<usize>().ok()?;
            if key != index.to_string() {
                return None;
            }
            list.get(index)?
        } else {
            node.get(key.as_str())?
        };
    }
    Some(node)
}
