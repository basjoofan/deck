#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum Platform {
    Mac,
    Linux,
    Windows,
}

impl Platform {
    pub const fn platform() -> Self {
        if Self::linux() {
            Self::Linux
        } else if Self::windows() {
            Self::Windows
        } else {
            Self::Mac
        }
    }

    pub const fn linux() -> bool {
        cfg!(any(target_os = "linux", target_os = "freebsd"))
    }

    pub const fn windows() -> bool {
        cfg!(target_os = "windows")
    }

    pub const fn mac() -> bool {
        !(Self::linux() || Self::windows())
    }
}
