// This file contains an enum representing different Linux distributions.

// Enum representing different Linux distributions.
pub enum Distro {
    Arch,
    Debian,
    Fedora,
    Unknown,
}

// Implementations for the Distro enum.
impl Distro {
    fn new() -> Distro {
        Distro::Unknown
    }
}
