use tiny_http::{Response, Server};

pub async fn server() {
    let srv = Server::http("0.0.0.0:8080").expect("Servidor no iniciado");
    println!("Servidor en http://localhost:8080");

    for req in srv.incoming_requests() {
        match req.url() {
            "/" => {
                let response = Response::from_data("home");
                let _ = req.respond(response);
            }
            u if u.starts_with("/cdn") => {
                let response = Response::from_data("cdn");
                let _ = req.respond(response);
            }
            u if u.starts_with("/api") => {
                let response = Response::from_data("api");
                let _ = req.respond(response);
            }
            _ => {
                let _ = req.respond(Response::empty(404));
            }
        }
    }
}
