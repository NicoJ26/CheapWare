pub mod specifications;
pub mod text;
pub mod identity;
pub use self::text::name_similarity;
pub use self::specifications::{
    compare_specifications,
    SpecificationMatch,
};


use crate::normalizer::extract_specifications;

use self::text::has_conflicting_model;

use self::identity::{
    has_conflicting_brand,
    has_conflicting_category,
};

/// Similitud mínima para considerar dos productos candidatos.
const SIMILARITY_THRESHOLD: u8 = 80;

/// Decisión final de la comparación.
#[derive(Debug, PartialEq)]
pub enum MatchDecision {
    Candidate,
    Rejected,
    Review,
}

/// Resultado completo de comparar dos productos.
#[derive(Debug, PartialEq)]
pub struct ProductMatch {
    /// Similitud entre los nombres, de 0 a 100.
    pub similarity: u8,

    /// Resultado de la comparación técnica.
    pub specification_match: SpecificationMatch,

    /// Decisión final.
    pub decision: MatchDecision,
}

/// Compara dos productos utilizando sus nombres y especificaciones.
pub fn process_products(
    first_name: &str,
    second_name: &str,
) -> ProductMatch {
    // Comparar los nombres.
    let similarity = name_similarity(first_name, second_name);

    // Extraer las especificaciones técnicas.
    let first_specs = extract_specifications(first_name);
    let second_specs = extract_specifications(second_name);

    // Comparar las especificaciones.
    let specification_match =
        compare_specifications(&first_specs, &second_specs);

    // Determinar el resultado final.
    let decision = if has_conflicting_brand(first_name, second_name)
        || has_conflicting_category(first_name, second_name)
        || has_conflicting_model(first_name, second_name)
    {
        MatchDecision::Rejected
    } else if similarity < SIMILARITY_THRESHOLD {
        MatchDecision::Rejected
    } else {
        match &specification_match {
            SpecificationMatch::Compatible => {
                MatchDecision::Candidate
            }
            SpecificationMatch::Incompatible(_) => {
                MatchDecision::Rejected
            }
            SpecificationMatch::Indeterminate => {
                MatchDecision::Review
            }
        }
    };

    ProductMatch {
        similarity,
        specification_match,
        decision,
    }
}

#[cfg(test)]
mod tests;
