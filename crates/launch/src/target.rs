// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The world or server a launch should enter once the game is up.

use shared::server_address::ServerAddress;

/// A server a launch enters.
///
/// [`raw`](Self::raw) is the address as the player or `servers.dat` wrote it.
/// Quick play matches that string against the game's server list, so it travels
/// unchanged; the old `--server`/`--port` arguments take the split halves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerTarget {
    pub raw: String,
    pub host: String,
    pub port: u16,
}

impl ServerTarget {
    /// Parses a stored address, keeping it for quick play and splitting it for
    /// the older arguments.
    pub fn parse(raw: impl Into<String>) -> Self {
        let raw = raw.into();
        let address = ServerAddress::parse(&raw);
        Self {
            raw,
            host: address.host,
            port: address.port,
        }
    }

    /// Builds a target from a host and port the launcher stores as separate
    /// fields, where there is no stored address string to preserve.
    pub fn from_host_port(host: impl Into<String>, port: Option<u16>) -> Self {
        let address = ServerAddress::from_host_port(host, port);
        Self {
            raw: address.to_string(),
            host: address.host,
            port: address.port,
        }
    }
}

/// Where a launch goes after the title screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LaunchTarget {
    Server(ServerTarget),
    /// The folder name under the instance's `saves/`, not the world's display
    /// name.
    World {
        folder: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_without_a_port_keeps_the_default() {
        let target = ServerTarget::parse("example.com");
        assert_eq!(target.raw, "example.com");
        assert_eq!(target.host, "example.com");
        assert_eq!(target.port, 25565);
    }

    #[test]
    fn a_stored_address_is_kept_verbatim_for_quick_play() {
        let target = ServerTarget::parse("example.com:25566");
        assert_eq!(target.raw, "example.com:25566");
        assert_eq!(target.host, "example.com");
        assert_eq!(target.port, 25566);
    }

    #[test]
    fn a_host_and_port_render_to_a_parsable_address() {
        let target = ServerTarget::from_host_port("::1", Some(25566));
        assert_eq!(target.raw, "[::1]:25566");
        assert_eq!(target.host, "::1");
        assert_eq!(target.port, 25566);
    }
}
