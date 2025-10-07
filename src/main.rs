use axum::{
    routing::{get, post, put, delete},
    Router, Json,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::{Serialize, Deserialize};
use serde_json::json;
use std::sync::{Arc, Mutex};
use std::net::SocketAddr;

#[derive(Serialize, Deserialize, Clone)]
struct Item {
    id: u32,
    name: String,
}

type Db = Arc<Mutex<Vec<Item>>>;

#[tokio::main]
async fn main() {
    let db: Db = Arc::new(Mutex::new(Vec::new()));

    let app = Router::new()
        .route("/", get(root_handler))
        .route("/items", post(create_item).get(list_items))
        .route("/items/{id}", 
            get(get_item)
                .put(update_item)
                .delete(delete_item)
        )
        .with_state(db);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running at http://{}", addr);

    axum::serve(
        tokio::net::TcpListener::bind(addr).await.unwrap(),
        app,
    )
    .await
    .unwrap();
}

async fn root_handler() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "message": "Welcome to Rust CRUD API with Axum 🚀",
        "endpoints": [
            "GET /items",
            "POST /items",
            "GET /items/{id}",
            "PUT /items/{id}",
            "DELETE /items/{id}"
        ]
    }))
}

async fn create_item(
    State(db): State<Db>,
    Json(item): Json<Item>,
) -> Json<Item> {
    let mut items = db.lock().unwrap();
    items.push(item.clone());
    Json(item)
}

async fn list_items(State(db): State<Db>) -> Json<Vec<Item>> {
    let items = db.lock().unwrap();
    Json(items.clone())
}

async fn get_item(
    Path(id): Path<u32>,
    State(db): State<Db>,
) -> impl IntoResponse {
    let items = db.lock().unwrap();
    if let Some(item) = items.iter().find(|i| i.id == id) {
        (StatusCode::OK, Json(json!(item)))
    } else {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Not Found"})))
    }
}

async fn update_item(
    Path(id): Path<u32>,
    State(db): State<Db>,
    Json(new_item): Json<Item>,
) -> impl IntoResponse {
    let mut items = db.lock().unwrap();
    if let Some(item) = items.iter_mut().find(|i| i.id == id) {
        item.name = new_item.name.clone();
        (StatusCode::OK, Json(json!(item)))
    } else {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Not Found"})))
    }
}

async fn delete_item(
    Path(id): Path<u32>,
    State(db): State<Db>,
) -> impl IntoResponse {
    let mut items = db.lock().unwrap();
    if let Some(pos) = items.iter().position(|i| i.id == id) {
        items.remove(pos);
        (StatusCode::OK, Json(json!({"message": "Deleted"})))
    } else {
        (StatusCode::NOT_FOUND, Json(json!({"error": "Not Found"})))
    }
}
