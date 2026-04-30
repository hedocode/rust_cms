# Rust CMS API

A basic Rust API project for a Content Management System.

## Features

- **Articles Management**
  - `GET /articles` - List all articles
  - `GET /articles/:id` - Get a specific article
  - `POST /articles` - Create a new article
  - `DELETE /articles/:id` - Delete an article

- **Users Management**
  - `GET /users` - List all users
  - `POST /users` - Create a new user

## Getting Started

### Prerequisites

- Rust installed ([rustup](https://rustup.rs/))

### Install Dependencies

```bash
cargo build
```

### Run the Server

```bash
cargo run
```

The server will start on `http://localhost:8080`

## API Endpoints

### Articles

| Method | Endpoint      | Description          |
|--------|---------------|----------------------|
| GET    | /articles     | Get all articles     |
| GET    | /articles/:id | Get article by ID    |
| POST   | /articles     | Create new article   |
| DELETE | /articles/:id | Delete article       |

### Users

| Method | Endpoint | Description          |
|--------|----------|----------------------|
| GET    | /users   | Get all users        |
| POST   | /users   | Create new user      |

## Request/Response Format

All responses are in JSON format.

### Create Article

```json
{
  "title": "Article Title",
  "content": "Article content here",
  "author": "Author Name",
  "published": true
}
```

### Create User

```json
{
  "username": "user123",
  "email": "user@example.com"
}
```
