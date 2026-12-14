use regex::Regex;
use std::time::SystemTime;

pub struct FilterOpts {
    pub extensions: Option<Vec<String>>,
    pub newer: Option<SystemTime>,
    pub older: Option<SystemTime>,
    pub regex: Option<Regex>,
}

pub struct ActionOpts {
    pub action: String,
    pub noop: bool,
    pub relative_links: bool,
    pub verbose: bool,
}
