use console::style;
use indicatif::ProgressBar;
use std::fmt::Display;

pub fn error(pb: &ProgressBar, message: impl Display) {
    pb.println(style(message).red().bold().to_string());
}

pub fn warn(pb: &ProgressBar, message: impl Display) {
    pb.println(style(message).yellow().bold().to_string());
}

pub fn info(pb: &ProgressBar, message: impl Display) {
    pb.println(style(message).cyan().to_string());
}

pub fn success(pb: &ProgressBar, message: impl Display) {
    pb.println(style(message).green().bold().to_string());
}