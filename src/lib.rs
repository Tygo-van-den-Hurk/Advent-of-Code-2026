//! ...

/// Just a bunch of frequently used things.
pub mod prelude {
    pub use ::rayon::prelude::*;
    pub use ::itertools::Itertools;
    pub use ::std::collections::HashMap;
    pub use ::std::collections::HashSet;
    pub use ::strum::IntoEnumIterator;
    pub use ::strum_macros::EnumIter;
    pub use ::std::sync::LazyLock;
    pub use ::anyhow::Context;
    pub use ::std::ops::AddAssign;
    pub use ::std::ops::Add;
    pub use ::std::ops::Div;
    pub use ::std::ops::Mul;
    pub use ::regex::Regex;
    pub use ::std::fmt;
}
