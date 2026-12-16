use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInfo {
    pub name: String,
    pub version: String,
    pub kind: String,
    pub commands: Vec<String>,
}

pub trait PrismPlugin: Send + Sync {
    fn name(&self) -> &str;
    fn version(&self) -> &str;
    fn commands(&self) -> Vec<&'static str>;
    fn invoke(&self, command: &str, payload: Value) -> Result<Value, String>;
}

#[derive(Default)]
pub struct PluginRegistry {
    plugins: HashMap<String, Box<dyn PrismPlugin>>,
}

impl PluginRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, plugin: Box<dyn PrismPlugin>) {
        self.plugins.insert(plugin.name().to_string(), plugin);
    }

    pub fn list(&self) -> Vec<PluginInfo> {
        let mut out: Vec<PluginInfo> = self
            .plugins
            .values()
            .map(|p| PluginInfo {
                name: p.name().to_string(),
                version: p.version().to_string(),
                kind: "native".to_string(),
                commands: p.commands().into_iter().map(String::from).collect(),
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    pub fn invoke(
        &self,
        plugin_name: &str,
        command: &str,
        payload: Value,
    ) -> Result<Value, String> {
        let plugin = self
            .plugins
            .get(plugin_name)
            .ok_or_else(|| format!("Plugin '{plugin_name}' is not registered"))?;
        plugin.invoke(command, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct EchoPlugin;
    impl PrismPlugin for EchoPlugin {
        fn name(&self) -> &str {
            "echo"
        }
        fn version(&self) -> &str {
            "1.0.0"
        }
        fn commands(&self) -> Vec<&'static str> {
            vec!["ping"]
        }
        fn invoke(&self, command: &str, payload: Value) -> Result<Value, String> {
            match command {
                "ping" => Ok(json!({ "pong": payload })),
                _ => Err(format!("Unknown command: {command}")),
            }
        }
    }

    #[test]
    fn registers_lists_and_invokes_plugins() {
        let mut reg = PluginRegistry::new();
        reg.register(Box::new(EchoPlugin));
        assert_eq!(reg.list().len(), 1);
        let res = reg.invoke("echo", "ping", json!("hello")).unwrap();
        assert_eq!(res["pong"], json!("hello"));
    }
}
