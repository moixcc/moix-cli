pub mod funtor;
pub mod moix;
pub mod nobit;

use std::io;

const VERSION: &str = "0.0.1";

pub fn version() -> io::Result<()> {
    println!("{}", VERSION);

    Ok(())
}

pub fn help() -> io::Result<()> {
    let doc = r#"MOIX Platform
  moix new DIRNAME
  moix dev PORT
  moix build
  moix deploy"#;

    println!("{}", doc);

    Ok(())
}
