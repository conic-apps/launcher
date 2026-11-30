// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! A Minecraft server address, split into the host and port pair the game's
//! arguments take.

use std::fmt;

/// The port Minecraft uses when the address does not name one.
pub const DEFAULT_PORT: u16 = 25565;

/// A server address split into its host and port.
///
/// The game's quick-play argument wants the address back as one string and the
/// older `--server`/`--port` pair wants it split, so the parsed form keeps both
/// halves addressable. IPv6 hosts are stored without brackets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerAddress {
    pub host: String,
    pub port: u16,
}

impl ServerAddress {
    /// Splits `host[:port]`, accepting a bracketed IPv6 host. An address that
    /// names no port keeps [`DEFAULT_PORT`].
    pub fn parse(raw: &str) -> Self {
        if let Some(rest) = raw.strip_prefix('[')
            && let Some((host, suffix)) = rest.split_once(']')
        {
            return Self {
                host: host.to_string(),
                port: suffix
                    .strip_prefix(':')
                    .and_then(|port| port.parse().ok())
                    .unwrap_or(DEFAULT_PORT),
            };
        }
        if let Some((host, port)) = raw.rsplit_once(':')
            && let Ok(port) = port.parse()
        {
            return Self {
                host: host.to_string(),
                port,
            };
        }
        Self {
            host: raw.to_string(),
            port: DEFAULT_PORT,
        }
    }

    /// Builds an address from a host the launcher stored as a separate field.
    /// Brackets already wrapping the host are removed; rendering adds them back
    /// for an IPv6 host, so the address parses to the same host and port.
    pub fn from_host_port(host: impl Into<String>, port: Option<u16>) -> Self {
        let host = host.into();
        let host = host
            .strip_prefix('[')
            .and_then(|host| host.strip_suffix(']'))
            .unwrap_or(&host)
            .to_string();
        Self {
            host,
            port: port.unwrap_or(DEFAULT_PORT),
        }
    }
}

impl fmt::Display for ServerAddress {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.host.contains(':') {
            write!(formatter, "[{}]:{}", self.host, self.port)
        } else {
            write!(formatter, "{}:{}", self.host, self.port)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_without_a_port_defaults_to_25565() {
        let address = ServerAddress::parse("example.com");
        assert_eq!(address.host, "example.com");
        assert_eq!(address.port, DEFAULT_PORT);
    }

    #[test]
    fn a_port_is_split_off_the_address() {
        let address = ServerAddress::parse("example.com:25566");
        assert_eq!(address.host, "example.com");
        assert_eq!(address.port, 25566);
    }

    #[test]
    fn a_bracketed_ipv6_host_keeps_its_colons() {
        let address = ServerAddress::parse("[2001:db8::1]:25570");
        assert_eq!(address.host, "2001:db8::1");
        assert_eq!(address.port, 25570);
        assert_eq!(address.to_string(), "[2001:db8::1]:25570");
    }

    #[test]
    fn a_host_with_a_non_numeric_suffix_is_not_a_port() {
        let address = ServerAddress::parse("example.com:minecraft");
        assert_eq!(address.host, "example.com:minecraft");
        assert_eq!(address.port, DEFAULT_PORT);
    }

    #[test]
    fn a_stored_host_and_port_render_back_to_the_same_address() {
        let address = ServerAddress::from_host_port("example.com", Some(25566));
        assert_eq!(address.to_string(), "example.com:25566");
        assert_eq!(ServerAddress::parse(&address.to_string()), address);

        let ipv6 = ServerAddress::from_host_port("::1", Some(25566));
        assert_eq!(ipv6.to_string(), "[::1]:25566");
        assert_eq!(ServerAddress::parse(&ipv6.to_string()), ipv6);
    }
}
