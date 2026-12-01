use comrak::{Options, markdown_to_html};
use std::fs;
use std::path::Path;

const VIDEO_PATTERN: &str = "<p>{VIDEO}</p>";
const NO_TARGET_BLANK_PATTERN: &str = "a href=";
const TARGET_BLANK_PATTERN: &str = "a target=\"_blank\" href=";

pub fn render(markdown_path: impl AsRef<Path>, video_html: &str) -> String {
    // We will output a blank if the file is not found
    let markdown_input = fs::read_to_string(markdown_path).unwrap_or_default();
    let mut markdown_output = markdown_to_html(&markdown_input, &Options::default());

    // Yes, it's pretty clunky, but it fits our purpose
    markdown_output = markdown_output
        .replace(VIDEO_PATTERN, video_html)
        .replace(NO_TARGET_BLANK_PATTERN, TARGET_BLANK_PATTERN);

    markdown_output
}
