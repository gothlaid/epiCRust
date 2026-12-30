//! What legendary prints while it installs a game.

use crate::language::{tr, Language};

/// legendary counts in MiB, the interface in megabytes.
const MB_IN_MIB: f64 = 1.048_576;

#[derive(Debug, PartialEq)]
pub enum Line {
    /// How much is left to download, in megabytes.
    DownloadSize(f64),
    /// Part of the current run that is done, from 0 to 1.
    Progress {
        fraction: f64,
        eta_seconds: u64,
    },
    /// Megabytes per second.
    Speed(f64),
    /// Every file is in place.
    Downloaded,
    /// legendary only logs this and carries on with a broken file.
    WriteFailed(String),
    /// Why the installation cannot start.
    Refused(String),
    Other,
}

pub fn parse(line: &str) -> Line {
    let line = line.trim();
    if let Some((_, reason)) = line.split_once("! Failure: ") {
        return Line::Refused(explain(reason));
    }
    let Some((source, message)) = line.split_once(": ") else {
        return Line::Other;
    };
    let message = message.trim();
    if let Some(file) = message
        .strip_prefix("Writing for ")
        .and_then(|rest| rest.strip_suffix(" failed!"))
        .filter(|_| source.contains("CRITICAL"))
    {
        return Line::WriteFailed(file.to_owned());
    }
    known(message).unwrap_or(Line::Other)
}

fn known(message: &str) -> Option<Line> {
    if message.starts_with("All done!") {
        return Some(Line::Downloaded);
    }
    if let Some(rest) = message.strip_prefix("Download size: ") {
        return Some(Line::DownloadSize(number(rest)? * MB_IN_MIB));
    }
    if let Some(rest) = message.strip_prefix("= Progress: ") {
        let (percent, _) = rest.split_once('%')?;
        let (_, eta) = rest.split_once("ETA: ")?;
        let eta_seconds = eta.split(':').try_fold(0, |sum, part| {
            Some(sum * 60 + part.trim().parse::<u64>().ok()?)
        })?;
        return Some(Line::Progress {
            fraction: (percent.parse::<f64>().ok()? / 100.0).clamp(0.0, 1.0),
            eta_seconds,
        });
    }
    let rest = message.strip_prefix("+ Download")?;
    Some(Line::Speed(
        number(rest.trim_start_matches(['\t', ' ', '-']))? * MB_IN_MIB,
    ))
}

fn number(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

fn explain(reason: &str) -> String {
    let space = reason
        .strip_prefix("Not enough available disk space! ")
        .and_then(|rest| rest.split_once(" < "))
        .and_then(|(free, needed)| Some((number(free)?, number(needed)?)));
    match space {
        Some((free, needed)) => {
            // GiB to gigabytes.
            let gb = |gib: f64| {
                let text = format!("{:.1}", gib * MB_IN_MIB * 1.024);
                match Language::current() {
                    Language::Ru => text.replace('.', ","),
                    Language::En => text,
                }
            };
            tr!(
                "не хватает места на диске: свободно {} ГБ, нужно {} ГБ",
                "not enough disk space: {} GB free, {} GB needed",
                gb(free),
                gb(needed)
            )
        }
        None => reason.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_log_of_legendary() {
        assert_eq!(
            parse(
                "[DLManager] INFO: = Progress: 12.50% (5/40), Running for 00:00:09, ETA: 01:02:03"
            ),
            Line::Progress {
                fraction: 0.125,
                eta_seconds: 3723
            }
        );
        assert_eq!(
            parse("[DLManager] INFO:  + Download\t- 1.00 MiB/s (raw) / 20.00 MiB/s (decompressed)"),
            Line::Speed(MB_IN_MIB)
        );
        assert_eq!(
            parse("[cli] INFO: Download size: 100.00 MiB (Compression savings: 20.0%)"),
            Line::DownloadSize(100.0 * MB_IN_MIB)
        );
        assert_eq!(
            parse("[DLManager] INFO: All done! Download manager quitting..."),
            Line::Downloaded
        );
        assert_eq!(
            parse("[DLManager] CRITICAL: Writing for Data/a: b.pak failed!"),
            Line::WriteFailed("Data/a: b.pak".to_owned())
        );
        assert_eq!(parse("[cli] INFO: Logging in..."), Line::Other);
        assert_eq!(parse("[DLManager] INFO: = Progress: broken"), Line::Other);
    }

    #[test]
    fn explains_missing_space() {
        assert_eq!(
            parse(" ! Failure: Not enough available disk space! 10.00 GiB < 50.00 GiB"),
            Line::Refused("не хватает места на диске: свободно 10,7 ГБ, нужно 53,7 ГБ".to_owned())
        );
    }
}
