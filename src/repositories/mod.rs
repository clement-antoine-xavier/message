//! Repository layer for data access.
//!
//! This module encapsulates all database operations, providing a clean
//! abstraction over the persistence layer. Repositories work with domain
//! models and return application errors.

#[cfg(test)]
mod tests;

pub mod message;
pub mod user;

pub use message::MessageRepository;
pub use user::UserRepository;
