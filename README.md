# Edtech-Auth

> **Secure Authentication Service** - Production-ready Rust authentication system for EdTech LMS.

---

**Edtech-Auth** provides a complete authentication solution for EdTech platforms featuring multi-factor authentication, organization hierarchies, and Excel-based user provisioning.

## 🛠️ Tech Stack

| Technology        | Purpose             |
|-------------------|---------------------|
| `axum` 0.7        | Web framework       |
| `sqlx` 0.7        | PostgreSQL async    |
| `jsonwebtoken`    | JWT tokens          |
| `argon2`          | Password hashing    |
| `ed25519-dalek`   | Signing             |
| `webauthn-rs`     | Passkeys (optional) |
| `totp-rs`         | TOTP MFA (optional) |

## ✨ Features

- 🔒 **Secure**         : Argon2 password hashing & constant-time comparisons.
- 🎟️ **Session**        : JWT-based stateless authentication.
- 🔑 **MFA**            : WebAuthn/Passkeys & TOTP support.
- 🏢 **Multi-tenant**   : Organization management.
- 📊 **Import**         : Excel user provisioning.

## 📁 Project Structure

```
Edtech-Auth/
└── edtech-auth/    # Main Rust crate
    ├── src/
    │   ├── main.rs
    │   ├── routes/
    │   └── ...
    └── Cargo.toml
```

## 🚀 Getting Started

```bash
cd edtech-auth

# Setup database
export DATABASE_URL="postgres://user:pass@localhost:5432/auth_db"

# Run migrations
sqlx migrate run

# Start server
cargo run --release
```

## 📄 License
MIT
