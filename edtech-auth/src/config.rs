//! Configuration module for EdTech Auth

use std::env;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub redis_url: String,
    pub jwt_issuer: String,
    pub jwt_audience: String,
    pub smtp_host: String,
    pub base_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://localhost/edtech_auth".into()),
            redis_url: env::var("REDIS_URL")
                .unwrap_or_else(|_| "redis://localhost:6379".into()),
            jwt_issuer: env::var("JWT_ISSUER")
                .unwrap_or_else(|_| "edtech-auth-service".into()),
            jwt_audience: env::var("JWT_AUDIENCE")
                .unwrap_or_else(|_| "edtech-lms-api".into()),
            smtp_host: env::var("SMTP_HOST")
                .unwrap_or_else(|_| "smtp.example.com".into()),
            base_url: env::var("BASE_URL")
                .unwrap_or_else(|_| "http://localhost:3000".into()),
        })
    }
}
