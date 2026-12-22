mod config_type;
mod create_config;
mod fmt_config;
mod options;

pub use self::fmt_config::{ConfigFile, FmtConfig, PartialConfig};
pub use self::options::{Color, NewlineStyle};

pub(crate) use self::fmt_config::InnerFmtConfig;
