use std::collections::HashMap;
use std::path::{Path, PathBuf};
use anyhow::anyhow;
use crate::system::contract::{EnvVars, FileSystem};
use crate::wasm_utils;

#[derive(Default)]
pub struct NodeJsSystem;

impl EnvVars for NodeJsSystem {
    fn prefixed(prefix: &str) -> anyhow::Result<HashMap<String, String>> {
        let full_env: HashMap<String, String> = serde_wasm_bindgen::from_value(wasm_utils::process::ENV.with(Clone::clone))
            .map_err(|e| anyhow!("Error deserializing env: {e:?}"))?;
        let filtered_env = full_env.into_iter()
            .filter_map(|(key, value)|
                key
                    .strip_prefix(prefix)
                    .map(|subkey| (subkey.to_string(), value))
            )
            .collect();
        Ok(filtered_env)
    }
}

impl FileSystem for NodeJsSystem {
    fn read_string(path: &Path) -> anyhow::Result<String> {
        let path_str = path.to_str()
            .ok_or_else(|| anyhow!("Path is not valid UTF-8: {:?}", path))?;
        let content = wasm_utils::read_file(path_str)
            .map_err(|e| anyhow!("Error reading file {:?}: {e:?}", path))?;
        String::from_utf8(content).map_err(|e| anyhow!("Invalid UTF-8 in {path:?}: {e}"))
    }

    fn write_string(path: &Path, content: &str) -> anyhow::Result<()> {
        let path_str = path.to_str()
            .ok_or_else(|| anyhow!("Path is not valid UTF-8: {:?}", path))?;
        wasm_utils::write_file(path_str, content)
            .map_err(|e| anyhow!("Error writing file {:?}: {e:?}", path))?;
        Ok(())
    }

    fn current_dir() -> anyhow::Result<PathBuf> {
        wasm_utils::resolve_path("")
            .map(PathBuf::from)
            .map_err(|e| anyhow!("Could not resolve current directory: {e:?}"))
    }

    fn is_a_dir(path: &Path) -> bool {
        let Some(path_str) = path.to_str() else { return false; };
        wasm_utils::is_directory(path_str).unwrap_or(false)
    }

    fn is_a_file(path: &Path) -> bool {
        let Some(path_str) = path.to_str() else { return false; };
        wasm_utils::is_file(path_str).unwrap_or(false)
    }
}
