// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The instance's `servers.dat`: the multiplayer list Minecraft keeps beside the
//! instance.
//!
//! The game writes it as NBT with every entry's name, address, optional icon and
//! a hidden flag. Names and icons are what the quick-join cards show, while the
//! address stays in its stored form because the game matches a quick-play
//! address against this list by string, not by parsed host and port.

use std::collections::HashMap;
use std::io::Read;

use fastnbt::Value;
use flate2::read::GzDecoder;
use shared::server_address::ServerAddress;
use storage::LOCATIONS;

use crate::error::*;

/// One server the player has saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerEntry {
    pub name: String,
    /// The address exactly as stored, so it can be handed back to the game
    /// unchanged.
    pub raw_address: String,
    pub host: String,
    pub port: u16,
    /// A `data:image/png;base64,` URL, when the entry has an icon.
    pub icon: Option<String>,
}

/// Reads the server list of one instance. A missing file is an empty list: a
/// fresh instance has none until the player adds a server in game.
pub fn read_server_list(instance_id: &str) -> Result<Vec<ServerEntry>> {
    let path = LOCATIONS
        .instances
        .get_instance_root(instance_id)
        .join("servers.dat");
    match std::fs::read(&path) {
        Ok(bytes) => parse_server_list(&bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error.into()),
    }
}

/// Parses the bytes of a `servers.dat`.
///
/// The game writes it uncompressed, but a hand-edited or converted file can be
/// gzip-compressed, so both shapes are accepted.
pub fn parse_server_list(bytes: &[u8]) -> Result<Vec<ServerEntry>> {
    let root: Value = match fastnbt::from_bytes(bytes) {
        Ok(root) => root,
        Err(uncompressed_error) => {
            let mut decoder = GzDecoder::new(bytes);
            let mut decoded = Vec::new();
            if decoder.read_to_end(&mut decoded).is_err() {
                return Err(uncompressed_error.into());
            }
            fastnbt::from_bytes(&decoded)?
        }
    };

    let Value::Compound(fields) = root else {
        return Ok(Vec::new());
    };
    let Some(Value::List(servers)) = fields.get("servers") else {
        return Ok(Vec::new());
    };

    Ok(servers.iter().filter_map(server_entry).collect())
}

fn server_entry(value: &Value) -> Option<ServerEntry> {
    let Value::Compound(fields) = value else {
        return None;
    };
    if hidden(fields) {
        return None;
    }
    let raw_address = string_field(fields, "ip").filter(|address| !address.is_empty())?;
    let name = string_field(fields, "name")
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| raw_address.clone());
    let address = ServerAddress::parse(&raw_address);
    Some(ServerEntry {
        name,
        raw_address,
        host: address.host,
        port: address.port,
        icon: string_field(fields, "icon")
            .filter(|icon| !icon.is_empty())
            .map(icon_data_url),
    })
}

fn string_field(fields: &HashMap<String, Value>, name: &str) -> Option<String> {
    match fields.get(name)? {
        Value::String(text) => Some(text.clone()),
        _ => None,
    }
}

/// `hidden` is written as a byte, but the tag width is not something a reader
/// should depend on.
fn hidden(fields: &HashMap<String, Value>) -> bool {
    let Some(value) = fields.get("hidden") else {
        return false;
    };
    match value {
        Value::Byte(value) => *value != 0,
        Value::Short(value) => *value != 0,
        Value::Int(value) => *value != 0,
        Value::Long(value) => *value != 0,
        _ => false,
    }
}

/// The game stores the icon as bare base64 PNG data; the interface draws it in
/// the URL form.
fn icon_data_url(icon: String) -> String {
    if icon.starts_with("data:") {
        return icon;
    }
    format!("data:image/png;base64,{icon}")
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::Compression;
    use flate2::write::GzEncoder;

    use super::*;

    fn entry(name: &str, ip: &str, extra: &[(&str, Value)]) -> Value {
        let mut fields = HashMap::from([
            ("name".to_string(), Value::String(name.to_string())),
            ("ip".to_string(), Value::String(ip.to_string())),
        ]);
        for (key, value) in extra {
            fields.insert((*key).to_string(), value.clone());
        }
        Value::Compound(fields)
    }

    fn servers(entries: Vec<Value>) -> Vec<u8> {
        fastnbt::to_bytes(&Value::Compound(HashMap::from([(
            "servers".to_string(),
            Value::List(entries),
        )])))
        .expect("servers.dat")
    }

    #[test]
    fn a_stored_server_keeps_its_address_and_splits_the_port() {
        let bytes = servers(vec![entry(
            "SMP",
            "play.example.com:25566",
            &[("icon", Value::String("AAAA".to_string()))],
        )]);
        let list = parse_server_list(&bytes).expect("parse");
        assert_eq!(
            list,
            [ServerEntry {
                name: "SMP".to_string(),
                raw_address: "play.example.com:25566".to_string(),
                host: "play.example.com".to_string(),
                port: 25566,
                icon: Some("data:image/png;base64,AAAA".to_string()),
            }]
        );
    }

    #[test]
    fn an_address_without_a_port_defaults_to_25565() {
        let list =
            parse_server_list(&servers(vec![entry("SMP", "example.com", &[])])).expect("parse");
        assert_eq!(list[0].port, 25565);
        assert_eq!(list[0].raw_address, "example.com");
    }

    #[test]
    fn an_ipv6_address_is_split_at_its_brackets() {
        let list =
            parse_server_list(&servers(vec![entry("v6", "[::1]:25570", &[])])).expect("parse");
        assert_eq!(list[0].host, "::1");
        assert_eq!(list[0].port, 25570);
        assert_eq!(list[0].raw_address, "[::1]:25570");
    }

    #[test]
    fn an_unnamed_server_falls_back_to_its_address() {
        let unnamed = Value::Compound(HashMap::from([(
            "ip".to_string(),
            Value::String("example.com".to_string()),
        )]));
        let list = parse_server_list(&servers(vec![unnamed])).expect("parse");
        assert_eq!(list[0].name, "example.com");
    }

    #[test]
    fn hidden_servers_are_not_listed() {
        let list = parse_server_list(&servers(vec![
            entry("visible", "a.example.com", &[]),
            entry("hidden", "b.example.com", &[("hidden", Value::Byte(1))]),
        ]))
        .expect("parse");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "visible");
    }

    #[test]
    fn an_entry_without_an_address_is_skipped() {
        let list = parse_server_list(&servers(vec![
            entry("broken", "", &[]),
            entry("SMP", "example.com", &[]),
        ]))
        .expect("parse");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name, "SMP");
    }

    #[test]
    fn a_gzip_compressed_file_is_accepted() {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(&servers(vec![entry("SMP", "example.com", &[])]))
            .expect("write");
        let compressed = encoder.finish().expect("finish");
        let list = parse_server_list(&compressed).expect("parse");
        assert_eq!(list[0].name, "SMP");
    }

    #[test]
    fn a_root_without_a_servers_list_is_empty() {
        let bytes = fastnbt::to_bytes(&Value::Compound(HashMap::new())).expect("nbt");
        assert!(parse_server_list(&bytes).expect("parse").is_empty());
    }

    #[test]
    fn random_bytes_are_an_error_not_a_panic() {
        assert!(parse_server_list(b"not nbt").is_err());
    }
}
