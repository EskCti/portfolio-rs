use leptos::prelude::*;
use leptos_router::hooks::{use_params_map, use_query_map};

use super::form::{ChangePasswordForm, LoginForm, ResetConfirmForm, ResetRequestForm};

#[component]
pub fn LoginPage() -> impl IntoView {
    let query = use_query_map();
    let error = move || query.read().get("error");
    let reset = move || query.read().get("reset");
    let (show_reset, set_show_reset) = signal(false);

    view! {
        <main class="flex min-h-screen items-center justify-center bg-background px-4">
            <div class="w-full max-w-sm rounded-lg border border-border bg-card p-6">
                <h1 class="text-xl font-bold text-foreground">"Entrar no sistema"</h1>
                <Show when=move || reset().is_some()>
                    <p class="mt-2 text-sm text-emerald-500">
                        {move || match reset().as_deref() {
                            Some("success") => "Senha alterada com sucesso. Faça login.".to_string(),
                            _ => "Se o e-mail existir, você receberá instruções".to_string(),
                        }}
                    </p>
                </Show>
                <Show when=move || error().is_some()>
                    <p class="mt-2 text-sm text-destructive">
                        {move || error().unwrap_or_default()}
                    </p>
                </Show>
                <LoginForm/>
                <button
                    r#type="button"
                    class="mt-4 text-sm text-primary underline"
                    on:click=move |_| set_show_reset.set(true)
                >
                    "Recuperar Senha"
                </button>
            </div>
            <Show when=move || show_reset.get()>
                <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 px-4">
                    <div class="w-full max-w-sm rounded-lg border border-border bg-card p-6">
                        <h2 class="text-lg font-bold text-foreground">"Recuperar Senha"</h2>
                        <ResetRequestForm/>
                        <button
                            r#type="button"
                            class="mt-3 text-sm text-muted-foreground"
                            on:click=move |_| set_show_reset.set(false)
                        >
                            "Fechar"
                        </button>
                    </div>
                </div>
            </Show>
        </main>
    }
}

#[component]
pub fn ResetPasswordPage() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let token = move || params.read().get("token").unwrap_or_default();
    let error = move || query.read().get("error");

    view! {
        <main class="flex min-h-screen items-center justify-center bg-background px-4">
            <div class="w-full max-w-sm rounded-lg border border-border bg-card p-6">
                <h1 class="text-xl font-bold text-foreground">"Definir nova senha"</h1>
                <Show when=move || error().is_some()>
                    <p class="mt-2 text-sm text-destructive">
                        {move || error().unwrap_or_default()}
                    </p>
                </Show>
                <ResetConfirmForm token=token()/>
            </div>
        </main>
    }
}

#[component]
pub fn SecurityPage() -> impl IntoView {
    let query = use_query_map();
    let error = move || query.read().get("error");
    let success = move || query.read().get("success").is_some();

    view! {
        <div>
            <h1 class="text-2xl font-bold">"Segurança"</h1>
            <p class="mt-2 text-muted-foreground">"Troque sua senha de acesso."</p>
            <Show when=move || success()>
                <p class="mt-4 text-sm text-emerald-500">"Senha alterada com sucesso."</p>
            </Show>
            <Show when=move || error().is_some()>
                <p class="mt-4 text-sm text-destructive">
                    {move || error().unwrap_or_default()}
                </p>
            </Show>
            <ChangePasswordForm/>
        </div>
    }
}
