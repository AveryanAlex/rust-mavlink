mod sync;

#[cfg(all(feature = "transport-tcp", not(target_arch = "wasm32")))]
pub mod tcp;

#[cfg(all(feature = "transport-udp", not(target_arch = "wasm32")))]
pub mod udp;

#[cfg(all(feature = "transport-direct-serial", not(target_arch = "wasm32")))]
pub mod direct_serial;

#[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
pub mod file;

#[cfg(any(
    all(feature = "transport-tcp", not(target_arch = "wasm32")),
    all(feature = "transport-udp", not(target_arch = "wasm32"))
))]
use std::io;
pub use sync::{Connectable, Connection, MavConnection, connect};

/// Returns the socket address for the given address.
#[cfg(any(
    all(feature = "transport-tcp", not(target_arch = "wasm32")),
    all(feature = "transport-udp", not(target_arch = "wasm32"))
))]
pub(crate) fn get_socket_addr<T: std::net::ToSocketAddrs>(
    address: &T,
) -> Result<std::net::SocketAddr, io::Error> {
    address
        .to_socket_addrs()?
        .next()
        .ok_or(io::Error::other("Host address lookup failed"))
}

#[cfg(feature = "tokio")]
mod r#async;
#[cfg(feature = "tokio")]
pub use r#async::{AsyncConnectable, AsyncMavConnection, connect_async};
