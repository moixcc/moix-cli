use crate::exit_error;

use super::get_args;
use minreq;
use ruzstd::encoding::{CompressionLevel, compress_to_vec};
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

pub fn put_all(path_root: PathBuf) -> io::Result<()> {
    let args = get_args(&path_root)?;
    let Some(url) = args.get("dev_url") else {
        exit_error("No existe `dev_url` en `dev.json`");
    };
    let Some(token) = args.get("dev_token") else {
        exit_error("No existe `dev_token` en `dev.json`");
    };

    put_index(&path_root, url, token)?;
    put_api(&path_root, url, token)?;

    Ok(())
}

/// Comprimir en `zstd` y enviar el archivo `index.html`
pub fn put_index(path_root: &PathBuf, url: &String, token: &String) -> io::Result<()> {
    // Comprimir
    let mut file = File::open(path_root.join("index.html"))?;
    let len = file.metadata().map(|m| m.len() as usize).unwrap_or(0);
    let mut buf = Vec::with_capacity(len);
    file.read_to_end(&mut buf)?;

    let compressed = compress_to_vec(&*buf, CompressionLevel::Fastest);
    drop(buf);

    // Enviar
    let Ok(resp) = minreq::put(format!("{}/dev/index", url))
        .with_header("Authorization", format!("Bearer {}", token))
        .with_header("Content-Type", "text/html; charset=utf-8")
        .with_header("Content-Encoding", "zstd")
        .with_body(compressed)
        .send()
    else {
        exit_error("No se ha podido enviar el `index.html`");
    };

    println!("{}", resp.as_str().unwrap_or_default());

    Ok(())
}

/// Enviar y reemplaza los scripts permitidos en la capeta `api`
/// y configurados en `config.json`.
pub fn put_api(_path_root: &PathBuf, _url: &String, _token: &String) -> io::Result<()> {
    // TODO: leer config.json > api : [paths/*.rhai]
    Ok(())
}
