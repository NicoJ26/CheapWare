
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
fn detects_multiple_categories() {
    let categories = super::identity::detect_categories(
        "Procesador Intel con placa de video NVIDIA"
    );

    assert!(categories.contains(&"procesador"));
    assert!(categories.contains(&"placa de video"));
}

#[test]
fn detects_category_conflicts_directly() {
    assert!(super::identity::has_conflicting_category(
        "Procesador Intel",
        "Placa de video NVIDIA"
    ));
}

#[test]
fn rejects_different_gpu_models() {
    let result = process_products(
        "Placa de video Nvidia GeForce RTX 4060 8GB",
        "Placa de video Nvidia GeForce RTX 4070 8GB",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_gpu_with_ti_suffix() {
    let result = process_products(
        "Placa de video Nvidia GeForce RTX 4060 8GB",
        "Placa de video Nvidia GeForce RTX 4060 Ti 8GB",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_super_versus_ti_super() {
    assert!(super::text::has_conflicting_model(
        "Placa de video RTX 4070 Super",
        "Placa de video RTX 4070 Ti Super",
    ));
}

#[test]
fn rejects_cpu_models_with_different_suffix_or_number() {
    assert!(super::text::has_conflicting_model(
        "Procesador Intel Core i5 12400F",
        "Procesador Intel Core i5 12400",
    ));

    assert!(super::text::has_conflicting_model(
        "Procesador Intel Core i5 12400F",
        "Procesador Intel Core i5 12600F",
    ));

    assert!(super::text::has_conflicting_model(
        "Procesador AMD Ryzen 5 5600",
        "Procesador AMD Ryzen 5 5600X",
    ));
}

#[test]
fn rejects_monitors_with_different_model_codes() {
    let result = process_products(
        "Monitor LG 24 pulgadas 24MK400H",
        "Monitor LG 24 pulgadas 24MP400",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_ram_with_different_frequency() {
    let result = process_products(
        "Memoria RAM Kingston Fury 16GB DDR4 3200MHz",
        "Memoria RAM Kingston Fury 16GB DDR4 3600MHz",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(
            vec!["Frecuencias".to_string()]
        )
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn accepts_same_ram_with_equivalent_frequency() {
    let result = process_products(
        "Memoria RAM Kingston Fury 16GB DDR4 3200MHz",
        "Memoria RAM Kingston Fury 16 GB DDR4 3200 MHz",
    );

    assert_eq!(result.decision, MatchDecision::Candidate);
}

#[test]
fn same_model_written_differently_is_not_a_conflict() {
    // Pegado o separado, con guion o sin él.
    assert!(!super::text::has_conflicting_model(
        "Placa de video RTX4060 8GB",
        "Placa de video RTX 4060 8GB",
    ));

    assert!(!super::text::has_conflicting_model(
        "Lenovo IdeaPad3",
        "Lenovo IdeaPad 3",
    ));

    // Capacidades, pulgadas, frecuencias y generación no son modelo.
    assert!(!super::text::has_conflicting_model(
        "Monitor Samsung 27\" Full HD 75Hz 1920x1080",
        "Monitor Samsung 27 pulgadas FHD 75 Hz",
    ));

    assert!(!super::text::has_conflicting_model(
        "Memoria DDR4 16GB 3200MHz",
        "Memoria DDR5 16GB 3200MHz",
    ));
}

#[test]
fn extra_part_numbers_are_not_a_conflict() {
    // Una tienda agrega el código de fábrica y la otra no.
    assert!(!super::text::has_conflicting_model(
        "Placa de video Nvidia RTX 4060 8GB",
        "Placa de video Nvidia RTX 4060 8GB Gigabyte GV-N4060GAMING OC",
    ));
}

#[test]
fn names_without_model_identifiers_are_not_a_conflict() {
    assert!(!super::text::has_conflicting_model(
        "Teclado Logitech mecanico",
        "Teclado Logitech inalambrico",
    ));
}
