use crate::utils::{EmitMode, Verbosity};

/// Trait for values that can be used in formatter configuration.
pub(crate) trait ConfigType: Sized {
    fn doc_hint() -> String;
}

impl ConfigType for bool {
    fn doc_hint() -> String {
        String::from("<boolean>")
    }
}

impl ConfigType for usize {
    fn doc_hint() -> String {
        String::from("<unsigned integer>")
    }
}

impl ConfigType for Verbosity {
    fn doc_hint() -> String {
        String::from("[quiet|verbose]")
    }
}

impl ConfigType for EmitMode {
    fn doc_hint() -> String {
        String::from("[files|stdout|diff]")
    }
}

macro_rules! config_type {
    (
        $(#[$enum_meta:meta])*
        pub enum $name:ident {
            $($(#[$variant_meta:meta])* $variant:ident),+ $(,)?
        }
    ) => {
        #[derive(Debug, Copy, Clone, Eq, PartialEq)]
        $(#[$enum_meta])*
        pub enum $name {
            $($(#[$variant_meta])* $variant),+
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $(
                        $name::$variant => write!(f, "{}", stringify!($variant)),
                    )+
                }
            }
        }

        impl ConfigType for $name {
            fn doc_hint() -> String {
                let mut variants = String::from("[");
                let mut first = true;
                $(
                    if !first {
                        variants.push('|');
                    }
                    first = false;
                    variants.push_str(stringify!($variant));
                )+
                variants.push(']');
                variants
            }
        }

        impl std::str::FromStr for $name {
            type Err = &'static str;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                $(
                    if stringify!($variant).eq_ignore_ascii_case(s) {
                        return Ok($name::$variant);
                    }
                )+
                Err(concat!("Bad variant, expected one of: ", $("`", stringify!($variant), "`", )+))
            }
        }

        impl serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                match self {
                    $(
                        $name::$variant => serializer.serialize_str(&stringify!($variant).to_ascii_lowercase()),
                    )+
                }
            }
        }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let value = String::deserialize(deserializer)?;
                value.parse().map_err(serde::de::Error::custom)
            }
        }
    };
}

pub(crate) use config_type;
