use super::config_type::{ConfigType, config_type};

config_type! {
    /// Controls whether formatter output uses terminal colors.
    pub enum Color {
        /// Requests colored output.
        Always,
        /// Disables colored output.
        Never,
        /// Uses colors when the output terminal supports them.
        Auto,
    }
}

#[allow(clippy::derivable_impls)]
impl Default for Color {
    fn default() -> Self {
        Color::Auto
    }
}

impl Color {
    pub(crate) fn use_colored_tty(self) -> bool {
        match self {
            Color::Always | Color::Auto => true,
            Color::Never => false,
        }
    }
}

config_type! {
    /// Controls the line endings used in formatted output.
    pub enum NewlineStyle {
        /// Preserves the first line-ending style detected in the input.
        Auto,
        /// Uses Windows-style CRLF line endings.
        Windows,
        /// Uses Unix-style LF line endings.
        Unix,
        /// Uses the platform-native line-ending style.
        Native,
    }
}

#[allow(clippy::derivable_impls)]
impl Default for NewlineStyle {
    fn default() -> Self {
        NewlineStyle::Auto
    }
}
