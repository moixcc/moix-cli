use std::{fs::File, path::PathBuf};
use tiny_http::{Header, Method, Response, ResponseBox, Server};

pub async fn http_server(path_root: PathBuf, port: &str) {
    let server =
        Server::http(&format!("0.0.0.0:{}", port)).expect(&format!("Error server on :{}", port));

    println!("Server http://localhost:{}", port);

    for req in server.incoming_requests() {
        match (req.method(), req.url()) {
            // Previene la solicitud automática del `favicon.ico`
            (Method::Get, "/favion.ico") => {
                let _ = req.respond(Response::empty(404));
            }
            // Consume y devuelve archivos dentro del directorio `cdn`
            (Method::Get, url) if url.starts_with("/cdn") => {
                let file_path = path_root.join(&url[1..]);

                let resp: ResponseBox = match File::open(file_path) {
                    Ok(file) => {
                        // TODO: consultar mimetype en config.json
                        let content_type =
                            Header::from_bytes("Content-Type", "application/octet-stream").unwrap();

                        Response::from_file(file).with_header(content_type).boxed()
                    }
                    Err(_) => Response::from_string("Not Found")
                        .with_status_code(404)
                        .boxed(),
                };
                let _ = req.respond(resp);
            }
            // Procesa guiones de Rhai dentro del directorio `api`
            (_, url) if url.starts_with("/api") => {
                let mut file_path = path_root.join(&url[1..]);

                file_path.add_extension("rhai");

                let resp: ResponseBox = match File::open(file_path) {
                    // TODO: procesador de souce Rhai
                    Ok(file) => Response::from_file(file).boxed(),
                    Err(_) => Response::from_string("Not Found")
                        .with_status_code(404)
                        .boxed(),
                };
                let _ = req.respond(resp);
            }
            // Consume y devuelve el contenido de `index.html`
            (Method::Get, _) => {
                let resp: ResponseBox = match File::open(path_root.join("index.html")) {
                    Ok(file) => Response::from_file(file).boxed(),
                    Err(_) => Response::from_string("No `index.html`")
                        .with_status_code(404)
                        .boxed(),
                };
                let _ = req.respond(resp);
            }
            // Default
            _ => {
                let _ = req.respond(Response::empty(404));
            }
        }
    }
}
