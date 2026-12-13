
use crate::normalizer::extract_specifications;

use super::specifications::{
    compare_specifications,
    SpecificationMatch,
};

use super::{
    process_products,
    MatchDecision,
};

#[test]
fn detects_compatible_products() {
    let first = extract_specifications(
        "Monitor Samsung 27 pulgadas 144Hz"
    );

    let second = extract_specifications(
        "Samsung Monitor 27 pulgadas 144Hz"
    );

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Compatible
    );
}

#[test]
fn detects_different_screen_sizes() {
    let first = extract_specifications(
        "Monitor Samsung 27 pulgadas"
    );

    let second = extract_specifications(
        "Monitor Samsung 24 pulgadas"
    );

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Incompatible(
            vec!["Tamaño de pantalla".to_string()]
        )
    );
}

#[test]
fn detects_different_memory_generations() {
    let first = extract_specifications(
        "Notebook Lenovo 16GB DDR4"
    );

    let second = extract_specifications(
        "Notebook Lenovo 16GB DDR5"
    );

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Incompatible(
            vec!["Generación de memoria RAM".to_string()]
        )
    );
}

#[test]
fn returns_indeterminate_when_information_is_missing() {
    let first = extract_specifications(
        "Monitor Samsung 27 pulgadas"
    );

    let second = extract_specifications(
        "Monitor Samsung 27 pulgadas 144Hz"
    );

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn detects_multiple_differences() {
    let first = extract_specifications(
        "Monitor Samsung 27 pulgadas Full HD 144Hz"
    );

    let second = extract_specifications(
        "Monitor Samsung 24 pulgadas 4K 60Hz"
    );

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Incompatible(vec![
            "Tamaño de pantalla".to_string(),
            "Resolución".to_string(),
            "Frecuencias".to_string(),
        ])
    );
}

#[test]
fn detects_different_storage_interfaces() {
    let first = extract_specifications("SSD Kingston 1TB NVMe");
    let second = extract_specifications("SSD Kingston 1TB SATA");

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Incompatible(
            vec!["Interfaces de almacenamiento".to_string()]
        )
    );
}


#[test]
fn detects_identical_names() {
    assert_eq!(
        super::text::name_similarity(
            "Monitor Samsung 27 pulgadas",
            "Monitor Samsung 27 pulgadas"
        ),
        100
    );
}

#[test]
fn ignores_word_order() {
    assert_eq!(
        super::text::name_similarity(
            "Monitor Samsung 27 pulgadas",
            "Samsung Monitor 27 pulgadas"
        ),
        100
    );
}

#[test]
fn detects_different_names() {
    let similarity = super::text::name_similarity(
        "Monitor Samsung 27 pulgadas",
        "Teclado Logitech mecanico"
    );

    assert!(similarity < 50);
}

#[test]
fn handles_empty_names() {
    assert_eq!(
        super::text::name_similarity("", ""),
        0
    );

    assert_eq!(
        super::text::name_similarity(
            "Monitor Samsung",
            ""
        ),
        0
    );
}

#[test]
fn identifies_products_as_candidates() {
    let result = process_products(
        "Monitor Samsung 27 pulgadas 144Hz",
        "Samsung Monitor 27 pulgadas 144Hz",
    );

    assert_eq!(result.similarity, 100);
    assert_eq!(result.decision, MatchDecision::Candidate);
}

#[test]
fn rejects_products_with_incompatible_specifications() {
    let result = process_products(
        "Monitor Samsung 27 pulgadas 144Hz",
        "Monitor Samsung 24 pulgadas 144Hz",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(
            vec!["Tamaño de pantalla".to_string()]
        )
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn requests_review_when_information_is_missing() {
    let result = process_products(
        "Monitor Samsung 27 pulgadas",
        "Monitor Samsung 27 pulgadas 144Hz",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Indeterminate
    );

    assert_eq!(result.decision, MatchDecision::Review);
}

#[test]
fn rejects_products_with_low_name_similarity() {
    let result = process_products(
        "Teclado Logitech mecanico",
        "Monitor Samsung 27 pulgadas",
    );

    assert!(result.similarity < 80);
    assert_eq!(result.decision, MatchDecision::Rejected);
}


#[test]
fn detects_compatible_products_with_equivalent_capacities() {
    let first = "Notebook Lenovo 16GB DDR4 SSD 1TB";
    let second = "Notebook Lenovo 16 GB DDR4 SSD 1000 GB";

    let result = process_products(first, second);

    println!("Similitud: {}", result.similarity);
    println!("Especificaciones: {:?}", result.specification_match);
    println!("Decisión: {:?}", result.decision);

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Compatible
    );

    assert_eq!(
        result.decision,
        MatchDecision::Candidate
    );
}

#[test]
fn returns_indeterminate_when_no_specifications_are_available() {
    let first = extract_specifications("Notebook Lenovo");
    let second = extract_specifications("Notebook Lenovo");

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn rejects_products_with_different_model_numbers() {
    let result = process_products(
        "Lenovo IdeaPad 3",
        "Lenovo IdeaPad 5",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_phone_models() {
    let result = process_products(
        "Samsung Galaxy A15",
        "Samsung Galaxy A25",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_tool_models() {
    let result = process_products(
        "Taladro Bosch GSB 13",
        "Taladro Bosch GSB 16",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_brands() {
    let result = process_products(
        "Taladro Bosch GSB 13",
        "Taladro Makita GSB 13",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_brands_despite_same_model() {
    let result = process_products(
        "Amoladora DeWalt 750W",
        "Amoladora Bosch 750W",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_categories() {
    let result = process_products(
        "Taladro Bosch GSB 13",
        "Amoladora Bosch GSB 13",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_from_different_product_families() {
    let result = process_products(
        "Monitor Samsung 27 pulgadas",
        "Notebook Samsung 27 pulgadas",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn detects_brand_conflicts_directly() {
    assert!(super::identity::has_conflicting_brand(
        "Taladro Bosch GSB 13",
        "Taladro Makita GSB 13",
    ));
}

#[test]
fn does_not_detect_brand_conflict_when_same() {
    assert!(!super::identity::has_conflicting_brand(
        "Taladro Bosch GSB 13",
        "Taladro Bosch GSB 13",
    ));
}

#[test]
fn detects_category_conflicts_directly() {
    assert!(super::identity::has_conflicting_category(
        "Taladro Bosch",
        "Amoladora Bosch",
    ));
}

#[test]
fn does_not_detect_category_conflict_when_same() {
    assert!(!super::identity::has_conflicting_category(
        "Taladro Bosch GSB 13",
        "Taladro Bosch GSB 16",
    ));
}