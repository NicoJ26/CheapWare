//Modulos principales

pub mod normalizer;
pub mod processor;
pub mod scheduler;

//Api publica del motor de comparacion
pub use processor::{
    MatchDecision,
    ProductMatch,
    SpecificationMatch,
    compare_specifications,
    compare_specifications_for_category,
    name_similarity,
    process_products,
};
