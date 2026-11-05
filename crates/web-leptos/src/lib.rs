#![recursion_limit = "256"]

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
        .route(
            "/auth/login",
            axum::routing::post(crate::features::auth::handlers::login),
        )
        .route(
            "/auth/logout",
            axum::routing::get(crate::features::auth::handlers::logout)
                .post(crate::features::auth::handlers::logout),
        )
        .route(
            "/auth/password-reset/request",
            axum::routing::post(crate::features::auth::handlers::request_password_reset),
        )
        .route(
            "/auth/password-reset/confirm",
            axum::routing::post(crate::features::auth::handlers::confirm_password_reset),
        )
        .route(
            "/auth/change-password",
            axum::routing::post(crate::features::auth::handlers::change_password),
        )
        .leptos_routes(&leptos_options, routes, {
            let leptos_options = leptos_options.clone();
            move || app::shell(leptos_options.clone())
        })
        .fallback(leptos_axum::file_and_error_handler(app::shell))
        .layer(axum::middleware::from_fn(
            crate::features::auth::handlers::guard,
        ))
        .with_state(leptos_options.clone());

    (app, leptos_options)
}
