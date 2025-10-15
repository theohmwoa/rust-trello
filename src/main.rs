#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use axum::Router;
    use leptos::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use rust_trello::*;
    use tower_http::services::ServeDir;

    dotenv::dotenv().ok();

    // Initialize database
    let pool = db::init_pool().await.expect("Failed to create database pool");

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run migrations");

    let conf = get_configuration(None).await.unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    // Build our application with routes
    let app = Router::new()
        .leptos_routes(&leptos_options, routes, App)
        .nest_service("/public", ServeDir::new("public"))
        .with_state(leptos_options);

    println!("Listening on http://{}", &addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // This is required for client-side rendering
}
