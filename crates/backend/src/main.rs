#[cfg(not(target_arch = "wasm32"))]
use actix_web::*;

#[cfg(not(target_arch = "wasm32"))]
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(web::resource("/").to(|| async { "hello world" }))
            .service(web::resource("/request").to(|| async { "request received" }))
            .service(web::resource("/worker_one").to(worker_one))
    })
    .bind(("127.0.0.1", 8420))?
    .run()
    .await
}

async fn worker_one(req: HttpRequest, input: String) -> HttpResponse {
    let points = input
        .split_whitespace()
        .into_iter()
        .map(|s| s.parse::<f64>().unwrap())
        .collect::<Vec<f64>>();

    let result: f64 = points.iter().sum();

    HttpResponse::Ok().body(result.to_string())
}
