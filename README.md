# Glacial Chromosphere - EdTech Auth System

> 🔐 **Clerk-like Authentication** - A production-ready Rust authentication system for EdTech LMS with WebAuthn, TOTP, and organization management.

## 📋 Overview

Glacial Chromosphere provides a complete authentication solution for EdTech platforms featuring multi-factor authentication, organization hierarchies, and Excel-based user provisioning.

---

## 🛠️ Tech Stack

| Technology | Purpose |
|------------|---------|
| `axum` 0.7 | Web framework |
| `sqlx` 0.7 | PostgreSQL async |
| `jsonwebtoken` | JWT tokens |
| `argon2` | Password hashing |
| `ed25519-dalek` | Signing |
| `webauthn-rs` | Passkeys (optional) |
| `totp-rs` | TOTP MFA (optional) |

---

## ✨ Features

- 🔒 Secure password hashing (Argon2)
- 🎟️ JWT-based sessions
- 🔑 WebAuthn/Passkeys support
- 📱 TOTP two-factor auth
- 🏢 Organization management
- 📊 Excel user import (`calamine`)
- ⏱️ Constant-time comparisons

---

## 📁 Project Structure

```
glacial-chromosphere/
└── edtech-auth/
    ├── src/
    │   ├── main.rs
    │   ├── routes/         # API endpoints
    │   ├── auth/           # Auth middleware
    │   ├── models/         # Data types
    │   └── db/             # Database layer
    └── Cargo.toml
```

---

## 🚀 Getting Started

```bash
cd edtech-auth

# Setup database
export DATABASE_URL="postgres://..."

# Run migrations
sqlx migrate run

# Start server
cargo run --release
```

---

## 🔧 Features

```toml
[features]
default = []
passkeys = ["webauthn-rs"]
totp = ["totp-rs"]
```

---

## 📄 License
MIT
