//! Launchers of other companies. Epic sells their games, but only they can
//! install and start them.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Partner {
    Ea,
    Ubisoft,
}

/// What came of asking to activate the Ubisoft games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Activation {
    Done,
    /// All of them were active already.
    Nothing,
    /// The page that links the accounts is open in the browser.
    NeedsLink,
}

impl Partner {
    /// Knows the names Epic uses and the ones of [`Partner::name`].
    pub fn from_store(store: &str) -> Option<Self> {
        match store.to_lowercase().as_str() {
            "origin" | "the ea app" | "ea app" => Some(Self::Ea),
            "ubisoftconnect" | "ubisoft connect" => Some(Self::Ubisoft),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Ea => "EA App",
            Self::Ubisoft => "Ubisoft Connect",
        }
    }

    pub fn download_page(self) -> &'static str {
        match self {
            Self::Ea => "https://www.ea.com/ea-app",
            Self::Ubisoft => "https://www.ubisoft.com/en-us/ubisoft-connect/download",
        }
    }

    /// Whether Windows knows a program for the links that start its games.
    /// Without one the link, which contains a sign-in code, must not be opened.
    #[cfg(windows)]
    pub fn is_installed(self) -> bool {
        use windows_sys::Win32::{
            Foundation::ERROR_SUCCESS,
            System::Registry::{RegCloseKey, RegOpenKeyExW, HKEY_CLASSES_ROOT, KEY_READ},
        };

        let key = match self {
            Self::Ea => "link2ea\\shell\\open\\command\0",
            Self::Ubisoft => "uplay\\shell\\open\\command\0",
        };
        let key: Vec<u16> = key.encode_utf16().collect();
        let mut handle = std::ptr::null_mut();
        // SAFETY: the name ends with a zero and lives until the call returns.
        let status =
            unsafe { RegOpenKeyExW(HKEY_CLASSES_ROOT, key.as_ptr(), 0, KEY_READ, &mut handle) };
        if status != ERROR_SUCCESS {
            return false;
        }
        // SAFETY: the key was opened above and is not used afterwards.
        unsafe { RegCloseKey(handle) };
        true
    }

    #[cfg(not(windows))]
    pub fn is_installed(self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_partners() {
        for store in ["Origin", "The EA App", Partner::Ea.name()] {
            assert_eq!(Partner::from_store(store), Some(Partner::Ea));
        }
        for store in ["UbisoftConnect", Partner::Ubisoft.name()] {
            assert_eq!(Partner::from_store(store), Some(Partner::Ubisoft));
        }
        assert_eq!(Partner::from_store("Other"), None);
    }
}
