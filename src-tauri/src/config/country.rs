/// Used if the system does not tell its country.
const FALLBACK: &str = "US";

/// Two-letter code of the country set in the system.
pub fn system() -> String {
    from_system()
        .filter(|code| code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()))
        .unwrap_or_else(|| FALLBACK.to_owned())
}

#[cfg(windows)]
fn from_system() -> Option<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultGeoName;

    let mut name = [0u16; 16];
    // SAFETY: the buffer is valid for the length that is passed with it.
    let length = unsafe { GetUserDefaultGeoName(name.as_mut_ptr(), name.len() as i32) };
    // The length includes the terminating zero.
    let length = usize::try_from(length).ok()?.checked_sub(1)?;
    String::from_utf16(name.get(..length)?).ok()
}

/// From a name such as `ru_KZ.UTF-8`.
#[cfg(not(windows))]
fn from_system() -> Option<String> {
    let locale = std::env::var("LC_ALL")
        .or_else(|_| std::env::var("LANG"))
        .ok()?;
    let (_, country) = locale.split_once('_')?;
    country.get(..2).map(str::to_owned)
}
