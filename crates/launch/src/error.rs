// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

use std::result;

use serde::Serialize;
use serde_with::serde_as;
use thiserror::Error;

pub type Result<T> = result::Result<T, Error>;

#[serde_as]
#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "message")]
pub enum Error {
    #[error("Another instance is launching")]
    AnothorInstanceLaunching,
    /// The process exited before it printed any of the startup markers, so the
    /// launch never became a game. The crash report, if any, is the thing to
    /// read.
    #[error("The game failed to start")]
    FailedBeforeStart,
    #[error(transparent)]
    Io(
        #[from]
        #[serde_as(as = "serde_with::DisplayFromStr")]
        std::io::Error,
    ),
    #[error(transparent)]
    VersionJsonParse(#[serde_as(as = "serde_with::DisplayFromStr")] serde_json::Error),

    #[error("Bad Version JSON, missing: {0}")]
    InvalidVersionJson(String),

    #[error("Invalid Minecraft version")]
    InvalidMinecraftVersion,

    #[error("Invalid Profile")]
    InvalidProfile,

    #[error("Instance broken: {0}")]
    InvalidInstance(String),

    #[error("This version cannot start into a world or server")]
    QuickJoinUnsupported,

    #[error("This version can only start into a server, not a world")]
    QuickJoinWorldUnsupported,

    #[error("Invalid quick join target: {0}")]
    InvalidQuickJoinTarget(String),

    #[error(transparent)]
    DecompressionFailed(
        #[from]
        #[serde_as(as = "serde_with::DisplayFromStr")]
        zip::result::ZipError,
    ),

    #[error(transparent)]
    Network(
        #[from]
        #[serde_as(as = "serde_with::DisplayFromStr")]
        reqwest::Error,
    ),

    #[error("No suitable Java runtime found")]
    NoSuitableJavaRuntime,

    // `account::Error` is not `Serialize`, and the app never serializes a launch
    // error, so this variant is left out of the serialized form.
    #[serde(skip)]
    #[error(transparent)]
    AccountError(#[from] account::Error),

    #[error(transparent)]
    Aborted(
        #[from]
        #[serde_as(as = "serde_with::DisplayFromStr")]
        tokio::task::JoinError,
    ),

    #[error("{0}")]
    ChecksumMissmatch(String),

    #[error("Unhandled Error")]
    Other,
}

impl From<version::Error> for Error {
    fn from(value: version::Error) -> Self {
        match value {
            version::Error::Io(error) => Self::Io(error),
            version::Error::JsonParse(error) => Self::VersionJsonParse(error),
            version::Error::InvalidVersionJson => Self::InvalidVersionJson("".to_string()),
            version::Error::InvalidMinecraftVersion => Self::InvalidMinecraftVersion,
        }
    }
}

impl From<instance::Error> for Error {
    fn from(value: instance::Error) -> Self {
        match value {
            instance::Error::Io(error) => Self::Io(error),
            instance::Error::TomlSer(error) => Self::InvalidInstance(error.to_string()),
            instance::Error::TomlDe(error) => Self::InvalidInstance(error.to_string()),
            instance::Error::InvalidInstanceConfig => {
                Self::InvalidInstance("Invalid instance config".to_string())
            }
        }
    }
}

impl From<install::Error> for Error {
    fn from(value: install::Error) -> Self {
        match value {
            install::Error::Io(error) => Self::Io(error),
            install::Error::Network(error) => Self::Network(error),
            install::Error::InstanceBroken => Self::InvalidInstance("".to_string()),
            install::Error::JsonParse(error) => Self::VersionJsonParse(error),
            install::Error::InvalidVersionJson(error) => Self::InvalidVersionJson(error),
            _ => Self::Other,
        }
    }
}

impl From<download::Error> for Error {
    fn from(value: download::Error) -> Self {
        match value {
            download::Error::Io(e) => Self::Io(e),
            download::Error::ChecksumMissmatch(e) => Self::ChecksumMissmatch(e),
            download::Error::Network(e) => Self::Network(e),
            download::Error::UrlParse(_) => Self::Other,
            download::Error::Aborted(error) => Self::Aborted(error),
        }
    }
}

impl From<java_discovery::Error> for Error {
    fn from(value: java_discovery::Error) -> Self {
        match value {
            java_discovery::Error::Io(error) => Self::Io(error),
            java_discovery::Error::NoSuitableJavaRuntime => Self::NoSuitableJavaRuntime,
            _ => Self::Other,
        }
    }
}
