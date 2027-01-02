use super::get_dev_args;
use minreq;
use ruzstd::encoding::{CompressionLevel, compress_to_vec};
use std::fs::File;
use std::io::{self, Read};
use std::path::PathBuf;

pub fn put_all(path_root: PathBuf) -> io::Result<()> {
    let args = get_dev_args(&path_root)?;
    let url = args.get("dev_url").expect("No `dev_url` in `dev.json`");
    let token = args.get("dev_token").expect("No `dev_token` in `dev.json`");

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
    let resp = minreq::put(format!("{}/dev/index", url))
        .with_header("Authorization", format!("Bearer {}", token))
        .with_header("Content-Type", "text/html; charset=utf-8")
        .with_header("Content-Encoding", "zstd")
        .with_body(compressed)
        .send()
        .expect("Could not send `index.html`");

    println!("Deployed:\n{}", resp.as_str().unwrap_or_default());

    Ok(())
}

/// Enviar y reemplaza los scripts permitidos en la capeta `api`
/// y configurados en `config.json`.
pub fn put_api(_path_root: &PathBuf, _url: &String, _token: &String) -> io::Result<()> {
    // TODO: leer config.json > api : [paths/*.rhai]
    Ok(())
}
