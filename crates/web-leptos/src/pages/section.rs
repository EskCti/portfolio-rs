use leptos::prelude::*;

#[component]
pub fn SectionPage(#[prop(into)] title: String) -> impl IntoView {
    view! {
        <div>
            <h1 class="text-2xl font-bold text-foreground">{title.clone()}</h1>
            <p class="mt-2 text-muted-foreground">
                "Seção em construção — entregue pelos épicos correspondentes."
            </p>
        </div>
    }
}
