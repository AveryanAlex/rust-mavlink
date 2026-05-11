#![cfg_attr(
    any(
        target_arch = "wasm32",
        not(any(
            feature = "transport-tcp",
            feature = "transport-udp",
            feature = "transport-direct-serial",
            feature = "transport-file"
        ))
    ),
    allow(unused_variables)
)]

use core::fmt::Display;
use std::io;
#[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
use std::path::PathBuf;

#[cfg(all(feature = "transport-direct-serial", not(target_arch = "wasm32")))]
use crate::connection::direct_serial::config::SerialConfig;
#[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
use crate::connection::file::config::FileConfig;
#[cfg(all(feature = "transport-tcp", not(target_arch = "wasm32")))]
use crate::connection::tcp::config::{TcpConfig, TcpMode};
#[cfg(all(feature = "transport-udp", not(target_arch = "wasm32")))]
use crate::connection::udp::config::{UdpConfig, UdpMode};

/// A parsed MAVLink connection address
pub enum ConnectionAddress {
    /// TCP client or server address
    #[cfg(all(feature = "transport-tcp", not(target_arch = "wasm32")))]
    Tcp(TcpConfig),
    /// UDP client, server or broadcast address
    #[cfg(all(feature = "transport-udp", not(target_arch = "wasm32")))]
    Udp(UdpConfig),
    /// Serial port address
    #[cfg(all(feature = "transport-direct-serial", not(target_arch = "wasm32")))]
    Serial(SerialConfig),
    /// File input address
    #[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
    File(FileConfig),
}

#[cfg(all(feature = "transport-tcp", not(target_arch = "wasm32")))]
impl From<TcpConfig> for ConnectionAddress {
    fn from(value: TcpConfig) -> Self {
        Self::Tcp(value)
    }
}

#[cfg(all(feature = "transport-udp", not(target_arch = "wasm32")))]
impl From<UdpConfig> for ConnectionAddress {
    fn from(value: UdpConfig) -> Self {
        Self::Udp(value)
    }
}

#[cfg(all(feature = "transport-direct-serial", not(target_arch = "wasm32")))]
impl From<SerialConfig> for ConnectionAddress {
    fn from(value: SerialConfig) -> Self {
        Self::Serial(value)
    }
}

#[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
impl From<FileConfig> for ConnectionAddress {
    fn from(value: FileConfig) -> Self {
        Self::File(value)
    }
}

impl Display for ConnectionAddress {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            #[cfg(all(feature = "transport-tcp", not(target_arch = "wasm32")))]
            Self::Tcp(connectable) => write!(f, "{connectable}"),
            #[cfg(all(feature = "transport-udp", not(target_arch = "wasm32")))]
            Self::Udp(connectable) => write!(f, "{connectable}"),
            #[cfg(all(feature = "transport-direct-serial", not(target_arch = "wasm32")))]
            Self::Serial(connectable) => write!(f, "{connectable}"),
            #[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
            Self::File(connectable) => write!(f, "{connectable}"),
            #[cfg(any(
                target_arch = "wasm32",
                not(any(
                    feature = "transport-tcp",
                    feature = "transport-udp",
                    feature = "transport-direct-serial",
                    feature = "transport-file"
                ))
            ))]
            _ => unreachable!("no native MAVLink transports are enabled"),
        }
    }
}

impl ConnectionAddress {
    /// Parse a MAVLink address string.
    ///
    ///  The address must be in one of the following formats:
    ///
    ///  * `tcpin:<addr>:<port>` to create a TCP server, listening for an incoming connection
    ///  * `tcpout:<addr>:<port>` to create a TCP client
    ///  * `udpin:<addr>:<port>` to create a UDP server, listening for incoming packets
    ///  * `udpout:<addr>:<port>` to create a UDP client
    ///  * `udpbcast:<addr>:<port>` to create a UDP broadcast
    ///  * `serial:<port>:<baudrate>` to create a serial connection
    ///  * `file:<path>` to extract file data, writing to such a connection does nothing
    ///
    /// # Errors
    ///
    /// - [`AddrNotAvailable`] if the address string could not be parsed as a valid MAVLink address
    ///
    /// [`AddrNotAvailable`]: io::ErrorKind::AddrNotAvailable
    pub fn parse_address(address: &str) -> Result<Self, io::Error> {
        let (protocol, address) = address.split_once(':').ok_or(io::Error::new(
            io::ErrorKind::AddrNotAvailable,
            "Protocol unsupported",
        ))?;
        match protocol {
            #[cfg(all(feature = "transport-direct-serial", not(target_arch = "wasm32")))]
            "serial" => Ok({
                let (port_name, baud) = address.split_once(':').ok_or(io::Error::new(
                    io::ErrorKind::AddrNotAvailable,
                    "Incomplete port settings",
                ))?;
                Self::Serial(SerialConfig::new(
                    port_name.to_string(),
                    baud.parse().map_err(|_| {
                        io::Error::new(io::ErrorKind::AddrNotAvailable, "Invalid baud rate")
                    })?,
                ))
            }),
            #[cfg(all(feature = "transport-tcp", not(target_arch = "wasm32")))]
            "tcpin" | "tcpout" => {
                let mode = if protocol == "tcpout" {
                    TcpMode::TcpOut
                } else {
                    TcpMode::TcpIn
                };
                Ok(Self::Tcp(TcpConfig::new(address.to_string(), mode)))
            }
            #[cfg(all(feature = "transport-udp", not(target_arch = "wasm32")))]
            "udpin" | "udpout" | "udpbcast" => Ok(Self::Udp(UdpConfig::new(
                address.to_string(),
                match protocol {
                    "udpin" => UdpMode::Udpin,
                    "udpout" => UdpMode::Udpout,
                    "udpbcast" => UdpMode::UdpBroadcast,
                    _ => unreachable!(),
                },
            ))),
            #[cfg(all(feature = "transport-file", not(target_arch = "wasm32")))]
            "file" => Ok(Self::File(FileConfig::new(PathBuf::from(address)))),
            _ => Err(io::Error::new(
                io::ErrorKind::AddrNotAvailable,
                "Protocol unsupported",
            )),
        }
    }
}
