use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use base64::write::EncoderWriter;
use std::fs::File;
use std::io::{self, BufReader, BufWriter};
use std::path::PathBuf;

pub fn base64_bytes(bytes: Vec<u8>) -> io::Result<Vec<u8>> {
    Ok(STANDARD.encode(bytes).as_bytes().to_vec())
}

/// Pasa un archivo a `Base64` con una extensión `.txt` en la
/// misma ruta del archivo original.
/// ```
/// # use std::path::PathBuf;
/// # use crate::moix_cli::moix::tools::base64_file;
/// # let file_path = "./example/assets/img/favicon.png";
/// let _ = base64_file(file_path);
/// ```
pub fn base64_file(file_path: &str) -> io::Result<()> {
    // Leer el archivo.
    let mut file = PathBuf::from(file_path.trim());
    let mut reader = BufReader::new(File::open(file.as_path())?);

    // Agregar extensión
    file.add_extension("txt");

    // Escribir el resultado.
    let writer = BufWriter::new(File::create(file.as_path())?);
    let mut encoder = EncoderWriter::new(writer, &STANDARD);

    io::copy(&mut reader, &mut encoder)?;
    encoder.finish()?;

    Ok(())
}
