use leptos::prelude::*;

#[component]
pub fn LoginPage() -> impl IntoView {
    let (error, set_error) = signal::<Option<String>>(None);

    view! {
        <main class="flex min-h-screen items-center justify-center bg-background px-4">
            <div class="w-full max-w-sm rounded-lg border border-border bg-card p-6">
                <h1 class="text-xl font-bold text-foreground">"Entrar no sistema"</h1>
                <p class="mt-1 text-sm text-muted-foreground">
                    "Autenticação será conectada no EP-001 (Identity & Access)."
                </p>
                <form
                    class="mt-6 flex flex-col gap-4"
                    on:submit=move |ev: leptos::ev::SubmitEvent| {
                        ev.prevent_default();
                        set_error.set(Some(
                            "Autenticação indisponível: backend de identidade em EP-001."
                                .to_string(),
                        ));
                    }
                >
                    <label class="flex flex-col gap-1 text-sm text-foreground">
                        "E-mail"
                        <input
                            r#type="email"
                            name="email"
                            required=true
                            class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                        />
                    </label>
                    <label class="flex flex-col gap-1 text-sm text-foreground">
                        "Senha"
                        <input
                            r#type="password"
                            name="password"
                            required=true
                            class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                        />
                    </label>
                    <Show when=move || error.get().is_some()>
                        <p class="text-sm text-destructive">
                            {move || error.get().unwrap_or_default()}
                        </p>
                    </Show>
                    <button
                        r#type="submit"
                        class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
                    >
                        "Entrar"
                    </button>
                </form>
            </div>
        </main>
    }
}
