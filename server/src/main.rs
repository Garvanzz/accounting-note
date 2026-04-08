use actix_web::{middleware, web, App, HttpServer};
use tracing::info;

mod models;
mod routes;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    info!("Starting accounting-server on 0.0.0.0:{port}");

    HttpServer::new(|| {
        App::new()
            .wrap(middleware::Logger::default())
            // Sync endpoints
            .route("/sync/push",    web::post().to(routes::sync::push))
            .route("/sync/pull",    web::get().to(routes::sync::pull))
            .route("/sync/resolve", web::post().to(routes::sync::resolve))
            // Backup endpoints
            .route("/backup/export", web::get().to(routes::backup::export))
            .route("/backup/import", web::post().to(routes::backup::import))
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
