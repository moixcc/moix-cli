use moix_cli::*;
use std::env;
use std::path::PathBuf;

/// Control de funcionalidades.
fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let path_root: PathBuf = env::current_dir()?;

    match refs.as_slice() {
        ["-v"] => println!("0.0.1"),
        ["new", dir_name] => moix::files::new_project(path_root, dir_name)?,
        _ => println!("Documentación en https://docs.rs/moix-cli"),
    }

    Ok(())
}
