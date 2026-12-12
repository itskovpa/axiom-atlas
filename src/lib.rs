pub mod art;
#[cfg(not(feature = "palace"))]
pub use art as edition;
#[cfg(feature = "palace")]
pub use art::palace as edition;
#[cfg(target_arch = "wasm32")]
mod player;
pub mod story;
