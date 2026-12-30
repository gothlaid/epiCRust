//! What legendary prints when it compares and transfers saves.

use super::CloudSave;

/// Returns `None` if the log does not tell the state of the saves.
pub fn cloud_save(log: &str) -> Option<CloudSave> {
    if log.contains("No cloud or local savegame found") {
        return Some(CloudSave::Missing);
    }
    if log.contains("is up to date, skipping") {
        return Some(CloudSave::SameAsLocal);
    }
    let (_, rest) = log.split_once("- Cloud save date: ")?;
    match rest.lines().next()?.trim() {
        "N/A" => Some(CloudSave::Missing),
        date => parse_date(date).map(CloudSave::At),
    }
}

/// legendary carries on after most errors, so the log has to be checked.
pub fn is_downloaded(log: &str) -> bool {
    log.contains("Successfully completed savegame download")
        && !log.contains("ERROR:")
        && !log.contains("CRITICAL:")
        && !log.contains("save data may be incomplete")
}

/// Having nothing that Epic wants to keep also counts.
pub fn is_uploaded(log: &str) -> bool {
    log.contains("Finished uploading savegame") || log.contains("No files to upload")
}

/// `2026-12-31 23:59:58` in UTC to seconds since 1970.
fn parse_date(text: &str) -> Option<u64> {
    let numbers = text
        .split(['-', ' ', ':'])
        .map(|part| part.parse::<u64>().ok())
        .collect::<Option<Vec<_>>>()?;
    let [year, month, day, hour, minute, second] = numbers[..] else {
        return None;
    };
    if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    // Counts years from March, so that a leap day is the last day.
    let (year, month) = if month > 2 {
        (year, month - 3)
    } else {
        (year - 1, month + 9)
    };
    let days = year * 365 + year / 4 - year / 100 + year / 400 + (month * 153 + 2) / 5 + day - 1;
    let days_until_1970 = 719_468;
    Some(((days - days_until_1970) * 24 + hour) * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_state_of_the_cloud() {
        let newer = "[cli] INFO: Cloud save for \"Fir\" is newer:\r\n[cli] INFO: - Cloud save date: 2024-02-29 12:30:15\r\n[cli] INFO: - Local save date: N/A\r\n";
        assert_eq!(cloud_save(newer), Some(CloudSave::At(1_709_209_815)));
        let local = "[cli] INFO: Local save for \"Fir\" is newer\n[cli] INFO: - Cloud save date: N/A\n[cli] INFO: - Local save date: 2024-02-29 12:30:15\n";
        assert_eq!(cloud_save(local), Some(CloudSave::Missing));
        let same = "[cli] INFO: Save game for \"Fir\" is up to date, skipping...";
        assert_eq!(cloud_save(same), Some(CloudSave::SameAsLocal));
        assert_eq!(cloud_save("[cli] INFO: Got 0 remote save game(s)"), None);
        assert_eq!(parse_date("1970-01-01 00:00:01"), Some(1));
        assert_eq!(parse_date("2024-01-01 00:00:00"), Some(1_704_067_200));
    }

    #[test]
    fn a_partial_download_is_a_failure() {
        let done = "[Core] INFO: Successfully completed savegame download.";
        assert!(is_downloaded(done));
        assert!(!is_downloaded(&format!(
            "[Core] ERROR: Download failed, status code: 500\n{done}"
        )));
        assert!(!is_downloaded(""));
    }
}
