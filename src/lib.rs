#![recursion_limit = "512"]
pub mod rust;
mod whitespace;

pub mod prelude {
    pub use crate::rust::*;
}
