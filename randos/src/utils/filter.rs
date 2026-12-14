use crate::utils::types::FilterOpts;
use anyhow::Context;
use camino::Utf8Path;
use std::fs;
use std::time::SystemTime;

pub fn is_candidate(file: &Utf8Path, opts: &FilterOpts) -> anyhow::Result<bool> {
    if !file.is_file() {
        return Ok(false);
    }

    if let Some(extensions) = &opts.extensions {
        match file.extension() {
            Some(file_ext) => {
                if extensions.iter().all(|e| e != file_ext) {
                    return Ok(false);
                }
            }
            None => return Ok(false),
        }
    }

    if let Some(rx) = &opts.regex
        && let Some(file_name) = file.file_name()
        && !rx.is_match(file_name)
    {
        return Ok(false);
    }

    if let Some(timestamp) = &opts.older
        && file_mtime(file)? > *timestamp
    {
        return Ok(false);
    }

    if let Some(timestamp) = &opts.newer
        && file_mtime(file)? < *timestamp
    {
        return Ok(false);
    }

    Ok(true)
}

fn file_mtime(file: &Utf8Path) -> anyhow::Result<SystemTime> {
    fs::metadata(file)
        .context(format!("cannot get metadata for {file}"))?
        .modified()
        .map_err(|e| e.into())
}

#[cfg(test)]
mod test {
    use super::*;
    use camino::Utf8PathBuf;
    use camino_tempfile_ext::prelude::*;
    use regex::Regex;
    use snltest::{epoch_to_time, fixture_dir};
    use std::fs::FileTimes;

    const TS_OLDEST: u64 = 1737100000;
    const TS_MARK_1: u64 = TS_OLDEST + 111111;
    const TS_MIDDLE: u64 = TS_OLDEST + 222222;
    const TS_MARK_2: u64 = TS_OLDEST + 333333;
    const TS_NEWEST: u64 = TS_OLDEST + 444444;
    const TEST_FILES: &[&str; 5] = &[
        "file_1.sfx",
        "file_2.sfx",
        "file_3.png",
        "file_4",
        "subdir/",
    ];

    #[test]
    fn test_is_candidates_age_filter_older_than() {
        let (_tempdir, dir) = set_up_timestamp_test();
        check_selection(
            &dir,
            &["oldest", "middle"],
            &["newest"],
            &FilterOpts {
                extensions: None,
                older: Some(epoch_to_time(TS_MARK_2)),
                newer: None,
                regex: None,
            },
        );
    }

    #[test]
    fn test_is_candidates_age_filter_newer_than() {
        let (_tempdir, dir) = set_up_timestamp_test();
        check_selection(
            &dir,
            &["newest"],
            &["oldest", "middle"],
            &FilterOpts {
                extensions: None,
                older: None,
                newer: Some(epoch_to_time(TS_MARK_2)),
                regex: None,
            },
        );
    }

    #[test]
    fn test_is_candidates_age_filter_between() {
        let (_tempdir, dir) = set_up_timestamp_test();
        check_selection(
            &dir,
            &["middle"],
            &["oldest", "newest"],
            &FilterOpts {
                extensions: None,
                older: Some(epoch_to_time(TS_MARK_2)),
                newer: Some(epoch_to_time(TS_MARK_1)),
                regex: None,
            },
        );
    }

    #[test]
    fn test_is_candidates_no_filter() {
        let (_tempdir, dir) = fixture_dir(TEST_FILES);
        check_selection(
            &dir,
            &["file_1.sfx", "file_2.sfx", "file_3.png", "file_4"],
            &["subdir"],
            &FilterOpts {
                extensions: None,
                older: None,
                newer: None,
                regex: None,
            },
        );
    }

    #[test]
    fn test_is_candidates_filter_extension() {
        let (_tempdir, dir) = fixture_dir(TEST_FILES);
        check_selection(
            &dir,
            &["file_3.png"],
            &["file_1.sfx", "file_2.sfx", "file_4", "subdir"],
            &FilterOpts {
                extensions: Some(vec!["txt".into(), "png".into()]),
                older: None,
                newer: None,
                regex: None,
            },
        );
    }

    #[test]
    fn test_is_candidates_filter_regex() {
        let (_tempdir, dir) = fixture_dir(TEST_FILES);
        check_selection(
            &dir,
            &["file_2.sfx", "file_3.png"],
            &["file_1.sfx", "file_4", "subdir"],
            &FilterOpts {
                extensions: None,
                older: None,
                newer: None,
                regex: Some(Regex::new("e_[23]").unwrap()),
            },
        );
    }

    #[test]
    fn test_is_candidates_regex_and_suffix() {
        let (_tempdir, dir) = fixture_dir(TEST_FILES);
        check_selection(
            &dir,
            &["file_3.png"],
            &["file_1.sfx", "file_2.sfx", "file_4", "subdir"],
            &FilterOpts {
                extensions: Some(vec!["png".into()]),
                older: None,
                newer: None,
                regex: Some(Regex::new("e_[23]").unwrap()),
            },
        );
    }

    #[test]
    fn test_is_candidates_no_regex_matches() {
        let (_tempdir, dir) = fixture_dir(TEST_FILES);
        check_selection(
            &dir,
            &[],
            TEST_FILES,
            &FilterOpts {
                extensions: None,
                older: None,
                newer: None,
                regex: Some(Regex::new("xyz").unwrap()),
            },
        );
    }

    #[test]
    fn test_is_candidates_no_suffix_matches() {
        let (_tempdir, dir) = fixture_dir(TEST_FILES);
        check_selection(
            &dir,
            &[],
            TEST_FILES,
            &FilterOpts {
                extensions: Some(vec!["merp".into(), "byerp".into()]),
                older: None,
                newer: None,
                regex: None,
            },
        );
    }

    fn set_up_timestamp_test() -> (Utf8TempDir, Utf8PathBuf) {
        let (_tempdir, dir) = fixture_dir(&["oldest", "middle", "newest"]);

        fs::set_times(
            dir.join("oldest"),
            FileTimes::new().set_modified(epoch_to_time(TS_OLDEST)),
        )
        .unwrap();

        fs::set_times(
            dir.join("middle"),
            FileTimes::new().set_modified(epoch_to_time(TS_MIDDLE)),
        )
        .unwrap();

        fs::set_times(
            dir.join("newest"),
            FileTimes::new().set_modified(epoch_to_time(TS_NEWEST)),
        )
        .unwrap();

        (_tempdir, dir)
    }

    #[track_caller]
    fn check_selection(dir: &Utf8Path, yes: &[&str], no: &[&str], opts: &FilterOpts) {
        yes.iter().for_each(|c| {
            assert!(
                is_candidate(&dir.join(c), opts).unwrap(),
                "{} expected but not selected",
                c
            )
        });

        no.iter().for_each(|c| {
            assert!(
                !is_candidate(&dir.join(c), opts).unwrap(),
                "{} not expected but selected",
                c
            )
        });
    }
}
