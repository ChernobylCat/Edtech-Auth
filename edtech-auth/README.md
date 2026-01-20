# EdTech Auth - Clerk-like Authentication System

A high-performance, security-hardened authentication system for EdTech LMS platforms, built in Rust.

## Features

- 🔐 **Multi-Session Management** - Multiple active accounts in one browser (Clerk-style)
- 🏢 **B2B Organizations** - Multi-tenancy with org context in JWTs
- ✨ **Magic Links & OTP** - Passwordless authentication
- 🎓 **Hierarchical Roles** - SuperAdmin → SchoolAdmin → Teacher → Student
- 📋 **Roster Sync** - Auto-provision from Dapodik/Excel
- 🔒 **Security Hardened** - Constant-time comparisons, atomic operations, RLS

## Quick Start

```bash
# 1. Generate Ed25519 keys
./scripts/generate_keys.sh

# 2. Set up environment
cp .env.example .env
# Edit .env with your database credentials

# 3. Run migrations
sqlx database create
sqlx migrate run

# 4. Start server
cargo run
```

## API Endpoints

### Authentication
- `POST /auth/magic-link` - Request magic link
- `GET /auth/verify?token=...` - Verify magic link
- `GET /auth/me` - Get current user

### Sessions
- `GET /session` - List active sessions
- `POST /session/logout` - Logout current session
- `POST /session/logout-all` - Logout all sessions
- `POST /session/refresh` - Refresh JWT token

### Organizations
- `GET /org` - List user's organizations
- `POST /org/switch` - Switch active organization
- `GET /org/:id/members` - List org members (admin only)

## Security

This implementation includes fixes for:
- ✅ Constant-time token comparison (anti-timing attack)
- ✅ Atomic token verification (prevents race conditions)
- ✅ Generic error messages (prevents user enumeration)
- ✅ spawn_blocking for CPU-intensive operations
- ✅ Row-Level Security for tenant isolation
- ✅ JWT iss/aud validation

## Stack

- **Language:** Rust
- **Framework:** Axum
- **Database:** PostgreSQL (sqlx)
- **Cache:** Redis (sessions)
- **Crypto:** Ed25519 (JWT), Argon2id (passwords)

## License

MIT
