//! Authentication module
//! 
//! Contains:
//! - Session extractors for Axum
//! - JWT handling
//! - Magic link service
//! - Password hashing
//! - Role-based access control

mod extractor;
mod jwt;
mod magic_link;
mod roles;

pub use extractor::{AuthError, AuthenticatedUser, OrgContext, SessionClaims};
pub use jwt::JwtService;
pub use magic_link::MagicLinkService;
pub use roles::{EdTechRole, RequireRole};
