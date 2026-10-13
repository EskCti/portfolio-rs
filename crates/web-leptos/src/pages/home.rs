use leptos::prelude::*;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <main class="min-h-screen bg-background text-foreground">
            <section class="mx-auto flex max-w-4xl flex-col items-center justify-center gap-4 px-6 py-24">
                <h1 class="text-4xl font-bold">"Portfólio EskCti"</h1>
                <p class="text-lg text-muted-foreground">
                    "Site público em construção — one-page será implementada no EP-006."
                </p>
                <a href="/sistema" class="mt-4 rounded-md bg-primary px-4 py-2 text-sm font-medium text-white">
                    "Acessar o sistema"
                </a>
            </section>
        </main>
    }
}
