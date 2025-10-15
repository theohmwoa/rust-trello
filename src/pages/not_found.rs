use leptos::*;

#[component]
pub fn NotFound() -> impl IntoView {
    view! {
        <div class="container mx-auto p-4">
            <h1 class="text-4xl font-bold mb-4">"404 - Page Not Found"</h1>
            <p class="text-gray-600">
                "The page you're looking for doesn't exist."
            </p>
            <a href="/" class="text-blue-500 hover:underline mt-4 inline-block">
                "Go back home"
            </a>
        </div>
    }
}
