use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::PathBuf;

const CHUNK: usize = 64 * 1024; // 64 KB
const OVERLAP: usize = 8; // </head> o </body>

/// Genera un bundle index.html con build.html y sus assets.
pub fn index(path_root: PathBuf) -> io::Result<()> {
    let build_html = File::open(path_root.join("build.html"))?;
    let index_html = File::create(path_root.join("index.html"))?;

    let mut reader = BufReader::with_capacity(CHUNK, build_html);
    let mut writer = BufWriter::with_capacity(CHUNK, index_html);

    let mut buf = vec![0u8; CHUNK + OVERLAP];
    let (mut filled, mut done_head, mut done_body, mut eof) = (0, false, false, false);

    // TODO: Leer contenido en assets/{css, js}
    let before_head = r#"<style></style><script type="module"></script>"#.as_bytes();
    // TODO: Leer contenido en assets/icons.svg y templates
    let before_body = r#"<svg></svg><template></template>"#.as_bytes();

    loop {
        // Final del archivo
        if !eof {
            let n = reader.read(&mut buf[filled..])?;
            eof = n == 0;
            filled += n;
        }
        if filled == 0 {
            break;
        }

        let safe_end = if eof {
            filled
        } else {
            filled.saturating_sub(OVERLAP)
        };
        let mut cur = 0;

        // TODO: eliminar espacios repetidos, saltos de línea
        // TODO: de ser posible copiar con menos uso de memoria
        while cur < safe_end {
            let slice = &buf[cur..filled];
            let head = (!done_head).then(|| find_ci(slice, b"</head>")).flatten();
            let body = (!done_body).then(|| find_ci(slice, b"</body>")).flatten();

            let (pos, inject, flag) = match (head, body) {
                (Some(h), Some(b)) if h < b => (h, before_head, &mut done_head),
                (Some(h), Some(b)) if b < h => (b, before_body, &mut done_body),
                (Some(h), _) => (h, before_head, &mut done_head),
                (None, Some(b)) => (b, before_body, &mut done_body),
                (None, None) => {
                    writer.write_all(&buf[cur..safe_end])?;
                    cur = safe_end;
                    break;
                }
            };

            writer.write_all(&slice[..pos])?;
            writer.write_all(inject)?;
            writer.write_all(&slice[pos..pos + 7])?;
            cur += pos + 7;
            *flag = true;
        }

        buf.copy_within(cur..filled, 0);
        filled -= cur;
    }

    writer.flush()?;

    println!("Generated `index.html`");

    Ok(())
}

/// Busca coincidencias en `&[u8]`
fn find_ci(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| {
        w.iter()
            .zip(needle)
            .all(|(a, b)| a.to_ascii_lowercase() == *b)
    })
}
