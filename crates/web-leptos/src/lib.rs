pub mod app;
pub mod components;
pub mod features;
pub mod layouts;
pub mod pages;
pub mod shared;

#[cfg(not(target_arch = "wasm32"))]
pub fn router() -> (axum::Router, leptos::prelude::LeptosOptions) {
    use axum::Router as AxumRouter;
    use leptos::prelude::get_configuration;
    use leptos_axum::{generate_route_list, LeptosRoutes};

    let conf = get_configuration(None).expect("leptos configuration");
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(app::App);

    let app = AxumRouter::new()
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || app::shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(app::shell))
        .with_state(leptos_options.clone());

    (app, leptos_options)
}
