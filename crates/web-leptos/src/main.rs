#[cfg(all(not(target_arch = "wasm32"), feature = "ssr"))]
#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();
    let (app, leptos_options) = web_leptos::router();
    let addr = leptos_options.site_addr;

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("Leptos SSR listening on http://{}", &addr);
    axum::serve(listener, app).await.unwrap();
}

#[cfg(not(all(not(target_arch = "wasm32"), feature = "ssr")))]
fn main() {}
