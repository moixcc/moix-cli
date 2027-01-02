use std::fs;
use std::path::PathBuf;

const DIR_PATHS: [&str; 7] = [
    "api",
    "assets/css",
    "assets/img",
    "assets/js",
    "cdn",
    "data",
    "templates",
];
const FILES: [[&str; 2]; 5] = [
    [".gitignore", "index.html\ndev.json\ndata"],
    [
        "dev.json",
        r#"{"dev_url":"https://httpbin.org/put#","dev_token":"TOKEN"}"#,
    ],
    ["build.html", "<html><head></head><body></body></html>"],
    ["config.json", "{}"],
    ["assets/icons.svg", "<svg></svg>"],
];

/// Creación de directorio `dir_name` para proyectos nuevos
/// en la carpeta actual `path_root`:
/// ```
/// # use std::path::PathBuf;
/// # use crate::moix_cli::moix::files::new_project;
/// # let (path_root, dir_name) = (PathBuf::from("."), "~test");
/// new_project(path_root, dir_name).unwrap();
/// ```
pub fn new_project(path_root: PathBuf, dir_name: &str) -> std::io::Result<()> {
    let dir_project = path_root.join(dir_name);

    // Crea directorios por defecto.
    DIR_PATHS.iter().for_each(|name| {
        fs::create_dir_all(dir_project.join(*name)).unwrap();
    });

    // Crea archivos por defecto.
    FILES.iter().for_each(|[path, contents]| {
        fs::write(dir_project.join(*path), *contents).unwrap();
    });

    println!("Created new project `{}`.", dir_name);

    Ok(())
}
