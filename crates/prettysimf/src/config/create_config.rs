/// A slimmed-down version of rustfmt's `create_config!` macro.
///
/// `FmtConfig` stores resolved values and tracks both values supplied by the
/// user and values used during formatting. `PartialConfig` stores only the
/// options supplied by TOML or the command line. `ConfigFile` is the content of
/// a `simfmt.toml` file.
///
/// The section of an option says what it is:
/// * `layout` options shape the formatted text. The `[simf]` and `[simpl]`
///   tables can override them for one language.
/// * `runtime` options control a single run. They are top level only, and hidden
///   from the documentation and from generated TOML.
macro_rules! create_config {
    (layout { $($layout:tt)+ } runtime { $($runtime:tt)+ }) => {
        create_config! { @options $($layout)+ $($runtime)+ }
        create_config! { @file layout { $($layout)+ } runtime { $($runtime)+ } }
    };

    (@options $($name:ident: $ty:ty = $default:expr, $description:expr;)+) => {
        /// Fully resolved formatter configuration.
        #[derive(Clone, Debug)]
        pub struct FmtConfig {
            // (was accessed, was explicitly set, value)
            $($name: (Cell<bool>, bool, $ty),)+
        }

        /// Optional configuration values used to override resolved settings.
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default, PartialEq)]
        pub struct PartialConfig {
            $(
                #[doc = $description]
                pub $name: Option<$ty>,
            )+
        }

        pub struct ConfigSetter<'a>(&'a mut FmtConfig);

        impl<'a> ConfigSetter<'a> {
            $(
                pub fn $name(&mut self, value: $ty) {
                    self.0.$name.2 = value;
                }
            )+
        }

        pub struct ConfigWasSet<'a>(&'a FmtConfig);

        impl<'a> ConfigWasSet<'a> {
            $(
                pub fn $name(&self) -> bool {
                    self.0.$name.1
                }
            )+
        }

        impl PartialConfig {
            /// Replaces each option with the corresponding value present in `other`.
            pub fn merge_from(&mut self, other: &Self) {
                $(
                    if other.$name.is_some() {
                        self.$name = other.$name.clone();
                    }
                )+
            }

            /// Parses and sets one configuration option by name.
            ///
            /// # Errors
            ///
            /// Returns an error if `key` is unknown or `val` cannot be parsed as
            /// the option's value type.
            pub fn override_value(&mut self, key: &str, val: &str) -> Result<(), &'static str> {
                match key {
                    $(
                        stringify!($name) => {
                            self.$name = Some(val.parse().map_err(|_| "Failed to parse value")?);
                            Ok(())
                        }
                    )+
                    _ => Err("Unknown configuration option"),
                }
            }

            /// Serialize only project formatting options. Runtime controls are
            /// deliberately omitted, matching rustfmt's `PartialConfig::to_toml`.
            ///
            /// # Errors
            ///
            /// Returns an error if the project formatting options cannot be
            /// serialized as TOML.
            pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
                let mut config = self.clone();
                $(
                    if FmtConfig::is_hidden_option(stringify!($name)) {
                        config.$name = None;
                    }
                )+
                toml::to_string(&config)
            }
        }

        impl FmtConfig {
            $(
                #[doc = concat!("Returns the configured `", stringify!($name), "` value and records it as used.")]
                pub fn $name(&self) -> $ty {
                    self.$name.0.set(true);
                    self.$name.2.clone()
                }
            )+

            /// Returns a setter for updating resolved configuration values.
            pub fn set(&mut self) -> ConfigSetter<'_> {
                ConfigSetter(self)
            }

            /// Returns an accessor for checking which options were explicitly set.
            pub fn was_set(&self) -> ConfigWasSet<'_> {
                ConfigWasSet(self)
            }

            /// Applies every value present in `partial` to this configuration.
            pub fn apply_override(&mut self, partial: PartialConfig) {
                $(
                    if let Some(value) = partial.$name {
                        self.$name.1 = true;
                        self.$name.2 = value;
                    }
                )+
            }

            /// Returns whether `name` identifies a known configuration option.
            pub fn is_valid_key(name: &str) -> bool {
                matches!(name, $(stringify!($name))|+)
            }

            /// Returns whether `val` can be parsed for the option named by `key`.
            pub fn is_valid_key_val(key: &str, val: &str) -> bool {
                match key {
                    $(
                        stringify!($name) => val.parse::<$ty>().is_ok(),
                    )+
                    _ => false,
                }
            }

            /// Options used by formatting or output emission, preserving their
            /// partial form instead of converting every value to `Some`.
            pub fn used_options(&self) -> PartialConfig {
                PartialConfig {
                    $($name: self.$name.0.get().then(|| self.$name.2.clone()),)+
                }
            }

            /// Propagate access information from a cloned config. Formatting
            /// sessions use a clone while borrowing the session as an output
            /// handler, so the original config must retain those access marks.
            pub fn record_used_options(&self, used: &PartialConfig) {
                $(
                    if used.$name.is_some() {
                        self.$name.0.set(true);
                    }
                )+
            }

            /// All resolved options, used by `--print-config default/current`.
            pub fn all_options(&self) -> PartialConfig {
                PartialConfig {
                    $($name: Some(self.$name.2.clone()),)+
                }
            }

            /// Writes documentation for user-facing configuration options.
            pub fn print_docs(out: &mut dyn Write) {
                writeln!(out, "Configuration Options:").unwrap();
                $(
                    if !Self::is_hidden_option(stringify!($name)) {
                        writeln!(
                            out,
                            "  {} {} (Default: {:?})",
                            stringify!($name),
                            <$ty as ConfigType>::doc_hint(),
                            $default
                        )
                        .unwrap();
                        writeln!(out, "    {}", $description).unwrap();
                        writeln!(out).unwrap();
                    }
                )+
            }
        }

        impl Default for FmtConfig {
            fn default() -> Self {
                Self {
                    $($name: (Cell::new(false), false, $default),)+
                }
            }
        }
    };

    (
        @file
        layout { $($layout:ident: $layout_ty:ty = $layout_default:expr, $layout_description:expr;)+ }
        runtime { $($runtime:ident: $runtime_ty:ty = $runtime_default:expr, $runtime_description:expr;)+ }
    ) => {
        /// Options of a single language: the type of the `[simf]` and `[simpl]` tables.
        #[derive(Debug, Clone, serde::Deserialize, Default, PartialEq)]
        pub(crate) struct LangConfig {
            $($layout: Option<$layout_ty>,)+
        }

        /// Contents of a `simfmt.toml` file.
        ///
        /// Top-level options apply to every language. The `[simf]` and `[simpl]`
        /// tables override the layout options for one of them.
        #[derive(Debug, Clone, serde::Deserialize, Default, PartialEq)]
        pub struct ConfigFile {
            $($layout: Option<$layout_ty>,)+
            $($runtime: Option<$runtime_ty>,)+
            #[serde(default)]
            simf: LangConfig,
            #[serde(default)]
            simpl: LangConfig,
        }

        impl ConfigFile {
            /// Returns the options that apply to `SimplicityHL`.
            #[must_use]
            pub fn get_simf_conf(&self) -> PartialConfig {
                self.resolve(&self.simf)
            }

            /// Returns the options that apply to Simplicity.
            #[must_use]
            pub fn get_simpl_conf(&self) -> PartialConfig {
                self.resolve(&self.simpl)
            }

            /// Returns whether `key` names a known option, such as `line_width` or
            /// `simpl.line_width`.
            #[must_use]
            pub fn is_valid_key(key: &str) -> bool {
                match key.split_once('.') {
                    Some(("simf" | "simpl", option)) => matches!(option, $(stringify!($layout))|+),
                    Some(_) => false,
                    None => FmtConfig::is_valid_key(key),
                }
            }

            fn resolve(&self, lang: &LangConfig) -> PartialConfig {
                PartialConfig {
                    $($layout: lang.$layout.or(self.$layout),)+
                    $($runtime: self.$runtime,)+
                }
            }
        }

        impl FmtConfig {
            /// Returns whether an option is an internal runtime control.
            pub fn is_hidden_option(name: &str) -> bool {
                matches!(name, $(stringify!($runtime))|+)
            }
        }
    };
}

pub(crate) use create_config;
