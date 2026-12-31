use moix_cli::moix::tools;
use moix_cli::*;
use std::env;
use std::path::PathBuf;

const VERSION: &str = "0.0.1";

/// Control de funcionalidades.
fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let path_root: PathBuf = env::current_dir()?;

    match refs.as_slice() {
        // General
        ["-v"] => println!("{}", VERSION),
        // Moix
        ["new", dir_name] => moix::files::new_project(path_root, dir_name)?,
        ["b64", file_path] => tools::base64_file(file_path)?,
        ["build"] => (),
        ["dev"] => (),
        // Funtor
        ["deploy"] => (),
        ["cdn", _file_path] => (),
        // Default
        _ => println!("Documentación en https://docs.rs/moix-cli"),
    }

    Ok(())
}
