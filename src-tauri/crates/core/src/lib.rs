//! The parts of xboxkeys that do not depend on Windows.

pub mod announce;
pub mod auto;
pub mod combo;
pub mod gate;
pub mod input;
pub mod launch;
pub mod mapper;
pub mod platform;
pub mod profile;
pub mod steam;
pub mod store;
pub mod wheel;

/// XInput shows a game at most four controllers.
pub const PLAYERS: usize = 4;
