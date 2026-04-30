use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{info, Level};
use tracing_subscriber::fmt;

#[derive(Debug, Serialize, Deserialize)]
struct Article {
    id: i32,
    title: String,
    content: String,
    author: String,
    published: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct NewArticle {
    title: String,
    content: String,
    author: String,
    published: bool,
}

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: i32,
    username: String,
    email: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct CreateUser {
    username: String,
    email: String,
}

type AppState = HashMap<String, Vec<Article>>;

#[tracing::instrument]
async fn get_articles(State(state): State<AppState>) -> Result<Json<Vec<Article>>, axum::http::StatusCode> {
    info!("Fetching all articles");
    Ok(Json(state.values().flatten().collect::<Vec<_>>()))
}

#[tracing::instrument]
async fn get_article(State(state): State<AppState>, path: String) -> Result<Json<Article>, axum::http::StatusCode> {
    info!("Fetching article: {}", path);
    if let Some(articles) = state.get(&path) {
        if let Some(article) = articles.first() {
            Ok(Json(article.clone()))
        } else {
            Err(axum::http::StatusCode::NOT_FOUND)
        }
    } else {
        Err(axum::http::StatusCode::NOT_FOUND)
    }
}

#[tracing::instrument]
async fn create_article(
    State(mut state): State<AppState>,
    Json(new_article_data): Json<NewArticle>,
) -> Result<Json<Article>, axum::http::StatusCode> {
    info!("Creating new article");
    let id = state.values().iter().flat_map(|v| v.len()).sum::<usize>() + 1;
    let new_article = Article {
        id,
        title: new_article_data.title.clone(),
        content: new_article_data.content.clone(),
        author: new_article_data.author.clone(),
        published: new_article_data.published,
    };
    state.insert(new_article_data.title.clone(), vec![new_article]);
    Ok(Json(new_article))
}

#[tracing::instrument]
async fn delete_article(
    State(mut state): State<AppState>,
    path: String,
) -> Result<Json<String>, axum::http::StatusCode> {
    info!("Deleting article");
    if let Some(mut articles) = state.get(&path) {
        articles.clear();
        state.insert(path, articles);
        Ok(Json("Article deleted successfully".into()))
    } else {
        Err(axum::http::StatusCode::NOT_FOUND)
    }
}

#[tracing::instrument]
async fn get_users(State(state): State<HashMap<String, Vec<User>>>) -> Result<Json<Vec<User>>, axum::http::StatusCode> {
    info!("Fetching users");
    Ok(Json(state.values().flatten().collect::<Vec<_>>()))
}

#[tracing::instrument]
async fn create_user(
    State(mut state): State<HashMap<String, Vec<User>>>,
    Json(new_user_data): Json<CreateUser>,
) -> Result<Json<User>, axum::http::StatusCode> {
    info!("Creating new user");
    let id = state.values().iter().flat_map(|v| v.len()).sum::<usize>() + 1;
    let new_user = User {
        id,
        username: new_user_data.username.clone(),
        email: new_user_data.email.clone(),
    };
    state.insert("users".to_string(), vec![new_user]);
    Ok(Json(new_user))
}

#[tokio::main]
async fn main() {
    info!("Starting Rust CMS API Server");

    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    let articles_state: AppState = HashMap::new();
    let users_state: HashMap<String, Vec<User>> = HashMap::new();

    let app = Router::new()
        .route("/articles", get(get_articles))
        .route("/articles/:path", get(get_article))
        .route("/articles/:path", post(create_article))
        .route("/articles/:path", delete(delete_article))
        .route("/users", get(get_users))
        .route("/users", post(create_user));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    info!("Server listening on 0.0.0.0:8080");

    axum::serve(listener, app).await.unwrap();
}
