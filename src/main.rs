use moix_cli::moix::tools;
use moix_cli::*;
use std::path::PathBuf;
use std::{env, io};

const VERSION: &str = "0.0.1";

/// Control de funcionalidades.
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let path_root: PathBuf = env::current_dir()?;

    match refs.as_slice() {
        // Moix
        ["new", dir_name] => moix::files::new_project(path_root, dir_name)?,
        ["b64", file_path] => tools::base64_file(file_path)?,
        ["build"] => moix::build::index(path_root)?,
        ["dev", port] => pollster::block_on(moix::http::server(port)),
        // Funtor
        ["deploy"] => funtor::deploy::put_all(path_root)?,
        ["cdn", _file_path] => (),
        // General
        ["-v"] => println!("{}", VERSION),
        _ => println!("Documentación en https://docs.rs/moix-cli"),
    }

    Ok(())
}
