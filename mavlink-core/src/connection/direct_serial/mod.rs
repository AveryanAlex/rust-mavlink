pub mod config;
mod sync;

#[cfg(all(feature = "tokio", not(target_arch = "wasm32")))]
mod r#async;

pub use sync::SerialConnection;
