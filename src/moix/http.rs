use tiny_http::{Method, Response, Server};

pub async fn server(port: &str) {
    let srv = Server::http(&format!("0.0.0.0:{}", port)).expect("Servidor no iniciado");
    // TODO: leer config.json

    println!("Servidor en http://localhost:{}", port);

    for req in srv.incoming_requests() {
        match (req.method(), req.url()) {
            (Method::Get, "/favion.ico") => {
                let _ = req.respond(Response::empty(404));
            }
            (Method::Get, url) if url.starts_with("/cdn") => {
                // TODO: leer del directorio ./cdn
                let resp = Response::from_data("cdn");
                let _ = req.respond(resp);
            }
            (_, url) if url.starts_with("/api") => {
                // TODO: ejecutar del directorio ./api
                let resp = Response::from_data("api");
                let _ = req.respond(resp);
            }
            (Method::Get, _) => {
                // TODO: responder con index.html
                let resp = Response::from_data("home");
                let _ = req.respond(resp);
            }
            _ => {
                let _ = req.respond(Response::empty(404));
            }
        }
    }
}
