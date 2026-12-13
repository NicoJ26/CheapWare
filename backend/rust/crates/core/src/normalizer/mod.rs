pub mod specifications;
pub mod text;

pub use specifications::{ProductSpecifications, extract_specifications};
pub use text::normalize_name;

#[cfg(test)]
mod tests;
