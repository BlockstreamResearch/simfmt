/// A language that simfmt can format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    /// `SimplicityHL`, usually in `.simf` files.
    #[default]
    Simf,
    /// Simplicity in its human-readable encoding, usually in `.simpl` files.
    Simpl,
}
