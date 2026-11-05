use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

use crate::features::auth::page::{LoginPage, ResetPasswordPage, SecurityPage};
use crate::layouts::admin_shell::AdminShell;
use crate::pages::dashboard::DashboardPage;
use crate::pages::examples::ExamplesPage;
use crate::pages::home::HomePage;

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
        <!DOCTYPE html>
        <html>
            <head>
                <meta charset="utf-8"/>
                <meta
                    name="viewport"
                    content="width=device-width, initial-scale=1"
                />
                <AutoReload options=options.clone()/>
                <HydrationScripts options/>
            </head>
            <body>
                <App/>
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Html {..} lang="pt-BR" class="dark"/>
        <Stylesheet id="leptos" href="/pkg/web-leptos.css"/>
        <Title text="Portfólio EskCti"/>
        <Router>
            <Routes fallback=|| view! { <p class="p-8">"Página não encontrada"</p> }>
                <Route path=path!("/") view=HomePage/>
                <Route path=path!("/sistema") view=LoginPage/>
                <Route path=path!("/sistema/recuperar/:token") view=ResetPasswordPage/>
                <Route
                    path=path!("/sistema/painel")
                    view=move || view! { <AdminShell><DashboardPage/></AdminShell> }
                />
                <Route
                    path=path!("/sistema/painel/security")
                    view=move || view! { <AdminShell><SecurityPage/></AdminShell> }
                />
                <Route
                    path=path!("/examples")
                    view=move || view! { <AdminShell><ExamplesPage/></AdminShell> }
                />
            </Routes>
        </Router>
    }
}
