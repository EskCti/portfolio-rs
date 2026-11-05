use leptos::prelude::*;

#[component]
pub fn LoginForm() -> impl IntoView {
    view! {
        <form method="post" action="/auth/login" class="mt-6 flex flex-col gap-4">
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
            <button
                r#type="submit"
                class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
            >
                "Entrar"
            </button>
        </form>
    }
}

#[component]
pub fn ResetRequestForm() -> impl IntoView {
    view! {
        <form method="post" action="/auth/password-reset/request" class="mt-4 flex flex-col gap-3">
            <label class="flex flex-col gap-1 text-sm text-foreground">
                "E-mail"
                <input
                    r#type="email"
                    name="email"
                    required=true
                    class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                />
            </label>
            <button
                r#type="submit"
                class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
            >
                "Enviar instruções"
            </button>
        </form>
    }
}

#[component]
pub fn ResetConfirmForm(token: String) -> impl IntoView {
    view! {
        <form
            method="post"
            action="/auth/password-reset/confirm"
            class="mt-6 flex flex-col gap-4"
        >
            <input r#type="hidden" name="token" value=token/>
            <label class="flex flex-col gap-1 text-sm text-foreground">
                "Nova senha"
                <input
                    r#type="password"
                    name="new_password"
                    required=true
                    minlength="8"
                    class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                />
            </label>
            <label class="flex flex-col gap-1 text-sm text-foreground">
                "Confirmar nova senha"
                <input
                    r#type="password"
                    name="confirm_password"
                    required=true
                    minlength="8"
                    class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                />
            </label>
            <button
                r#type="submit"
                class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
            >
                "Redefinir senha"
            </button>
        </form>
    }
}

#[component]
pub fn ChangePasswordForm() -> impl IntoView {
    view! {
        <form method="post" action="/auth/change-password" class="mt-6 flex max-w-md flex-col gap-4">
            <label class="flex flex-col gap-1 text-sm text-foreground">
                "Senha atual"
                <input
                    r#type="password"
                    name="current_password"
                    required=true
                    class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                />
            </label>
            <label class="flex flex-col gap-1 text-sm text-foreground">
                "Nova senha"
                <input
                    r#type="password"
                    name="new_password"
                    required=true
                    minlength="8"
                    class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                />
            </label>
            <label class="flex flex-col gap-1 text-sm text-foreground">
                "Confirmar nova senha"
                <input
                    r#type="password"
                    name="confirm_password"
                    required=true
                    minlength="8"
                    class="rounded-md border border-border bg-background px-3 py-2 text-foreground"
                />
            </label>
            <button
                r#type="submit"
                class="rounded-md bg-primary px-4 py-2 text-sm font-medium text-white"
            >
                "Alterar senha"
            </button>
        </form>
    }
}
