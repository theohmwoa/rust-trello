use leptos::*;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <div class="container mx-auto p-4">
            <h1 class="text-4xl font-bold mb-8">"Rust Trello"</h1>
            <div class="bg-white rounded-lg shadow p-6">
                <h2 class="text-2xl font-semibold mb-4">"Welcome!"</h2>
                <p class="text-gray-600">
                    "Your Trello clone is ready. Start building your boards!"
                </p>
            </div>
        </div>
    }
}
