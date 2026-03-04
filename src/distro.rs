// This file contains an enum representing different Linux distributions.

// Enum representing different Linux distributions.
#[derive(Debug)]
pub enum Distro {
    Arch,
    Debian,
    Fedora,
    Unknown,
}

// Implementations for the Distro enum.
impl Distro {
    // Returns a new Distro with the default value (Unknown).
    fn new() -> Distro {
        unimplemented!()
    }

    // Returns the name of the given Distro.
    fn get_name_distro(distro: Distro) -> &'static str {
        match distro {
            Distro::Arch => "Arch",
            Distro::Debian => "Debian",
            Distro::Fedora => "Fedora",
            Distro::Unknown => "Unknown",
        }
    }
    fn check_distro() -> Distro {
        unimplemented!()
    }
}
