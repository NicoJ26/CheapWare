pub mod text;
pub mod specifications;

pub use text::normalize_name;
pub use specifications::{
    extract_specifications,
    ProductSpecifications,
};

#[cfg(test)]
mod tests;