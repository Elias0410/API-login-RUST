use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use uuid::Uuid;

// Lo que vive en tu tabla de Postgres
#[derive(Debug, FromRow, Serialize)]
pub struct User {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    #[serde(skip_serializing)] // Seguridad: nunca se envía en el JSON de respuesta
    pub password_hash: String,
}

// Lo que recibes cuando alguien se loguea
#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}