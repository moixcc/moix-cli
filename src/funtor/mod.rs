pub mod api;
pub mod cdn;
pub mod deploy;

use nanoserde::DeJson;
use std::collections::HashMap;
use std::path::PathBuf;
use std::{fs, io};

pub type DevArgs = HashMap<String, String>;

pub fn get_args(path_root: &PathBuf) -> io::Result<DevArgs> {
    let dev_str = fs::read_to_string(path_root.join("dev.json"))
        .map_err(|_| "Se requiere `dev.json`")
        .unwrap();
    let dev_args: DevArgs = DeJson::deserialize_json(&dev_str)
        .map_err(|_| "Formato no valido en `dev.json`")
        .unwrap();

    Ok(dev_args)
}
