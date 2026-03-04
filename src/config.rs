use crate::distro::{self, Distro};

/// State of the Zapret package.
#[derive(Debug)]
enum ZapretState {
    Installed,
    Failed,
    Updating,
    NotInstalled,
}

/// Configuration for the Zirs.
#[derive(Debug)]
struct Config {
    distro: Distro,
    zapret: ZapretState,
}
