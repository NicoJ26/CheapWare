use crate::normalizer::extract_specifications;

use super::specifications::{
    SpecificationMatch, compare_specifications, compare_specifications_for_category,
};

use super::{MatchDecision, process_products};

///LUEGO BORRAR
use super::identity::detect_categories;
use super::name_similarity;

#[test]
fn detects_compatible_products() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas 144Hz");

    let second = extract_specifications("Samsung Monitor 27 pulgadas 144Hz");

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Compatible
    );
}

#[test]
fn detects_different_screen_sizes() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas");

    let second = extract_specifications("Monitor Samsung 24 pulgadas");

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Incompatible(vec!["Tamaño de pantalla".to_string()])
    );
}

#[test]
fn detects_different_memory_generations() {
    let first = extract_specifications("Notebook Lenovo 16GB DDR4");

    let second = extract_specifications("Notebook Lenovo 16GB DDR5");

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Incompatible(vec!["Generación de memoria RAM".to_string()])
    );
}

#[test]
fn returns_indeterminate_when_information_is_missing() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas");

    let second = extract_specifications("Monitor Samsung 27 pulgadas 144Hz");

    assert_eq!(
        compare_specifications(&first, &second),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn detects_multiple_differences() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas Full HD 144Hz");

    let second = extract_specifications("Monitor Samsung 24 pulgadas 4K 60Hz");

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
        SpecificationMatch::Incompatible(vec!["Interfaces de almacenamiento".to_string()])
    );
}

#[test]
fn detects_identical_names() {
    assert_eq!(
        super::text::name_similarity("Monitor Samsung 27 pulgadas", "Monitor Samsung 27 pulgadas"),
        100
    );
}

#[test]
fn ignores_word_order() {
    assert_eq!(
        super::text::name_similarity("Monitor Samsung 27 pulgadas", "Samsung Monitor 27 pulgadas"),
        100
    );
}

#[test]
fn detects_different_names() {
    let similarity =
        super::text::name_similarity("Monitor Samsung 27 pulgadas", "Teclado Logitech mecanico");

    assert!(similarity < 50);
}

#[test]
fn handles_empty_names() {
    assert_eq!(super::text::name_similarity("", ""), 0);

    assert_eq!(super::text::name_similarity("Monitor Samsung", ""), 0);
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
        SpecificationMatch::Incompatible(vec!["Tamaño de pantalla".to_string()])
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
    let result = process_products("Teclado Logitech mecanico", "Monitor Samsung 27 pulgadas");

    assert!(result.similarity < 80);
    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn detects_compatible_products_with_equivalent_capacities() {
    let first = "Notebook Lenovo 16GB DDR4 SSD 1TB";
    let second = "Notebook Lenovo 16 GB DDR4 SSD 1000 GB";

    let result = process_products(first, second);

    assert_eq!(result.specification_match, SpecificationMatch::Compatible);

    assert_eq!(result.decision, MatchDecision::Candidate);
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
    let result = process_products("Lenovo IdeaPad 3", "Lenovo IdeaPad 5");

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_brands() {
    let result = process_products("Taladro Bosch GSB 13", "Taladro Makita GSB 13");

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_brands_despite_same_model() {
    let result = process_products("Amoladora DeWalt 750W", "Amoladora Bosch 750W");

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_products_with_different_categories() {
    let result = process_products("Taladro Bosch GSB 13", "Amoladora Bosch GSB 13");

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
    let categories =
        super::identity::detect_categories("Procesador Intel con placa de video NVIDIA");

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
        SpecificationMatch::Incompatible(vec!["Frecuencias".to_string()])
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

#[test]
fn category_monitor_compares_screen_size() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas");
    let second = extract_specifications("Monitor Samsung 24 pulgadas");

    assert!(matches!(
        compare_specifications_for_category(&first, &second, Some("monitor")),
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn category_monitor_compares_resolution() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas Full HD");
    let second = extract_specifications("Monitor Samsung 27 pulgadas 4K");

    assert!(matches!(
        compare_specifications_for_category(&first, &second, Some("monitor")),
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn category_monitor_compares_refresh_rate() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas 144Hz");
    let second = extract_specifications("Monitor Samsung 27 pulgadas 60Hz");

    assert!(matches!(
        compare_specifications_for_category(&first, &second, Some("monitor")),
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn category_ram_compares_memory_generation() {
    let first = extract_specifications("Memoria RAM Kingston 16GB DDR4");
    let second = extract_specifications("Memoria RAM Kingston 16GB DDR5");

    assert!(matches!(
        compare_specifications_for_category(&first, &second, Some("memoria ram")),
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn category_storage_compares_interfaces() {
    let first = extract_specifications("SSD Kingston 1TB NVMe");
    let second = extract_specifications("SSD Kingston 1TB SATA");

    assert!(matches!(
        compare_specifications_for_category(&first, &second, Some("almacenamiento")),
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn category_gpu_compares_video_memory() {
    let first = extract_specifications("RTX 4060 8GB");
    let second = extract_specifications("RTX 4060 16GB");

    assert!(matches!(
        compare_specifications_for_category(&first, &second, Some("placa de video")),
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn monitor_ignores_ram_generation() {
    let first = extract_specifications("Monitor Samsung 27 pulgadas DDR4");
    let second = extract_specifications("Monitor Samsung 27 pulgadas DDR5");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("monitor")),
        SpecificationMatch::Compatible
    );
}

#[test]
fn processor_does_not_require_additional_specifications() {
    let first = extract_specifications("Procesador Intel Core i5 12400F");
    let second = extract_specifications("Procesador Intel Core i5 12400F");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("procesador")),
        SpecificationMatch::Compatible
    );
}

#[test]
fn rejects_gpu_with_different_video_memory() {
    let result = process_products(
        "Placa de video ASUS RTX 4060 8GB",
        "Placa de video ASUS RTX 4060 16GB",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(vec!["Memoria de video".to_string()])
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn rejects_monitor_with_different_refresh_rate() {
    let result = process_products(
        "Monitor Samsung 27 pulgadas Full HD 144Hz",
        "Monitor Samsung 27 pulgadas Full HD 60Hz",
    );

    assert!(matches!(
        result.specification_match,
        SpecificationMatch::Incompatible(_)
    ));

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn requests_review_when_ram_information_is_missing() {
    let result = process_products(
        "Memoria RAM Kingston Fury 16GB DDR4",
        "Memoria RAM Kingston Fury",
    );

    assert_eq!(result.decision, MatchDecision::Review);
}

#[test]
fn unsupported_category_returns_indeterminate() {
    let first = extract_specifications("Gabinete ASUS 750W");

    let second = extract_specifications("Gabinete ASUS 850W");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("gabinete")),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn unsupported_category_does_not_compare_generic_capacities() {
    let first = extract_specifications("Gabinete ASUS 8GB");

    let second = extract_specifications("Gabinete ASUS 16GB");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("gabinete")),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn requests_review_for_unsupported_product_category() {
    let result = process_products("Gabinete ASUS modelo X 750W", "Gabinete ASUS modelo X 850W");

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Indeterminate
    );

    assert_eq!(result.decision, MatchDecision::Review);
}

#[test]
fn technical_power_differences_are_not_model_conflicts() {
    assert!(!super::text::has_conflicting_model(
        "Fuente ASUS 750W 80 Plus Gold",
        "Fuente ASUS 850W 80 Plus Gold",
    ));
}

#[test]
fn rejects_power_supplies_with_different_wattage() {
    let result = process_products(
        "Fuente ASUS 750W 80 Plus Gold",
        "Fuente ASUS 850W 80 Plus Gold",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(vec!["Potencia".to_string()])
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn accepts_power_supplies_with_same_wattage() {
    let result = process_products(
        "Fuente ASUS 750W 80 Plus Gold",
        "Fuente ASUS 750 W 80 Plus Gold",
    );

    assert_eq!(result.decision, MatchDecision::Candidate);
}

#[test]
fn requests_review_when_power_supply_wattage_is_missing() {
    let result = process_products("Fuente ASUS 750W 80 Plus Gold", "Fuente ASUS 80 Plus Gold");

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Indeterminate
    );

    assert_eq!(result.decision, MatchDecision::Review);
}

#[test]
fn detects_power_supply_category() {
    assert_eq!(
        super::identity::detect_categories("Fuente ASUS 750W"),
        vec!["fuente"]
    );
}

#[test]
fn motherboard_rejects_different_sockets() {
    let first = extract_specifications("Motherboard ASUS PRIME B550M-A AM4 ATX");
    let second = extract_specifications("Motherboard ASUS PRIME B550M-A AM5 ATX");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("motherboard")),
        SpecificationMatch::Incompatible(vec!["Socket".to_string()])
    );
}

#[test]
fn motherboard_rejects_different_form_factors() {
    let first = extract_specifications("Motherboard ASUS PRIME B550M-A AM4 ATX");
    let second = extract_specifications("Motherboard ASUS PRIME B550M-A AM4 Micro-ATX");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("motherboard")),
        SpecificationMatch::Incompatible(vec!["Formato de motherboard".to_string()])
    );
}

#[test]
fn motherboard_accepts_same_socket_and_form_factor() {
    let first = extract_specifications("Motherboard ASUS PRIME B550M-A AM4 ATX");
    let second = extract_specifications("Motherboard ASUS PRIME B550M-A AM4 ATX");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("motherboard")),
        SpecificationMatch::Compatible
    );
}

#[test]
fn motherboard_returns_indeterminate_when_information_is_missing() {
    let first = extract_specifications("Motherboard ASUS PRIME B550M-A AM4 ATX");
    let second = extract_specifications("Motherboard ASUS PRIME B550M-A AM4");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("motherboard")),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn rejects_motherboards_with_different_sockets() {
    let result = process_products(
        "Motherboard ASUS PRIME B550M-A AM4 ATX",
        "Motherboard ASUS PRIME B550M-A AM5 ATX",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(vec!["Socket".to_string()])
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn accepts_motherboards_with_same_socket_and_form_factor() {
    let result = process_products(
        "Motherboard ASUS PRIME B550M-A AM4 ATX",
        "Motherboard ASUS PRIME B550M-A AM4 ATX",
    );

    assert_eq!(result.specification_match, SpecificationMatch::Compatible);

    assert_eq!(result.decision, MatchDecision::Candidate);
}

#[test]
fn requests_review_when_motherboard_information_is_missing() {
    let result = process_products(
        "Motherboard ASUS PRIME B550M-A AM4 ATX",
        "Motherboard ASUS PRIME B550M-A AM4",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Indeterminate
    );

    assert_eq!(result.decision, MatchDecision::Review);
}

#[test]
fn rejects_motherboards_with_different_form_factors() {
    let result = process_products(
        "Motherboard ASUS PRIME B550M-A AM4 ATX",
        "Motherboard ASUS PRIME B550M-A AM4 Micro-ATX",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(vec!["Formato de motherboard".to_string()])
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn storage_rejects_ssd_vs_hdd() {
    let first = extract_specifications("SSD Seagate 1TB SATA 2.5 pulgadas");
    let second = extract_specifications("HDD Seagate 1TB SATA 2.5 pulgadas");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("almacenamiento")),
        SpecificationMatch::Incompatible(vec!["Tipo de almacenamiento".to_string()])
    );
}

#[test]
fn storage_rejects_different_form_factors() {
    let first = extract_specifications("SSD Kingston 1TB SATA 2.5 pulgadas");
    let second = extract_specifications("SSD Kingston 1TB SATA M.2");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("almacenamiento")),
        SpecificationMatch::Incompatible(vec!["Formato físico de almacenamiento".to_string()])
    );
}

#[test]
fn storage_accepts_identical_specifications() {
    let first = extract_specifications("SSD Kingston 1TB NVMe M.2");
    let second = extract_specifications("SSD Kingston 1TB NVMe M.2");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("almacenamiento")),
        SpecificationMatch::Compatible
    );
}

#[test]
fn storage_requests_review_when_type_is_missing() {
    let first = extract_specifications("SSD Kingston 1TB NVMe M.2");
    let second = extract_specifications("Kingston 1TB NVMe M.2");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("almacenamiento")),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn rejects_storage_with_different_types() {
    let result = process_products(
        "SSD Kingston NV2 1TB NVMe M.2",
        "HDD Kingston NV2 1TB SATA 2.5 pulgadas",
    );

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Incompatible(vec![
            "Tipo de almacenamiento".to_string(),
            "Interfaces de almacenamiento".to_string(),
            "Formato físico de almacenamiento".to_string(),
        ])
    );

    assert_eq!(result.decision, MatchDecision::Rejected);
}

#[test]
fn accepts_identical_storage_products() {
    let result = process_products(
        "SSD Kingston NV2 1TB NVMe M.2",
        "SSD Kingston NV2 1TB NVMe M.2",
    );

    assert_eq!(result.specification_match, SpecificationMatch::Compatible);

    assert_eq!(result.decision, MatchDecision::Candidate);
}

#[test]
fn requests_review_when_storage_type_is_missing() {
    let result = process_products("SSD Kingston NV2 1TB NVMe M.2", "Kingston NV2 1TB NVMe M.2");

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Indeterminate
    );

    assert_eq!(result.decision, MatchDecision::Review);
}

#[test]
fn cooling_rejects_different_cooling_types() {
    let first = extract_specifications("Cooler DeepCool Air Cooler 1x120mm AM4");
    let second = extract_specifications("Cooler DeepCool AIO Water Cooling 1x120mm AM4");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("refrigeracion")),
        SpecificationMatch::Incompatible(vec!["Tipo de refrigeracion".to_string()])
    );
}

#[test]
fn cooling_rejects_different_fan_sizes() {
    let first = extract_specifications("Cooler DeepCool Air Cooler 1x120mm AM4");
    let second = extract_specifications("Cooler DeepCool Air Cooler 1x140mm AM4");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("refrigeracion")),
        SpecificationMatch::Incompatible(vec!["Tamanos de ventiladores".to_string()])
    );
}

#[test]
fn cooling_rejects_different_radiator_sizes() {
    let first = extract_specifications("Cooler DeepCool AIO Radiador 240mm 2x120mm AM4");
    let second = extract_specifications("Cooler DeepCool AIO Radiador 360mm 3x120mm AM4");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("refrigeracion")),
        SpecificationMatch::Incompatible(vec![
            "Tamanos de radiador".to_string(),
            "Cantidad de ventiladores".to_string(),
        ])
    );
}

#[test]
fn cooling_rejects_different_supported_sockets() {
    let first = extract_specifications("Cooler DeepCool Air Cooler 1x120mm AM4");
    let second = extract_specifications("Cooler DeepCool Air Cooler 1x120mm AM5");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("refrigeracion")),
        SpecificationMatch::Incompatible(vec!["Sockets compatibles".to_string()])
    );
}

#[test]
fn cooling_accepts_identical_specifications() {
    let first = extract_specifications("Cooler DeepCool AIO Radiador 240mm 2x120mm AM4 AM5");

    let second = extract_specifications("Cooler DeepCool AIO Radiador 240mm 2x120mm AM4 AM5");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("refrigeracion")),
        SpecificationMatch::Compatible
    );
}

#[test]
fn cooling_returns_indeterminate_when_information_is_missing() {
    let first = extract_specifications("Cooler DeepCool AIO Radiador 240mm 2x120mm AM4");

    let second = extract_specifications("Cooler DeepCool AIO Radiador 240mm");

    assert_eq!(
        compare_specifications_for_category(&first, &second, Some("refrigeracion")),
        SpecificationMatch::Indeterminate
    );
}

#[test]
fn cooling_rejects_different_radiators_through_process_products() {
    let result = process_products(
        "Cooler DeepCool LS720 AIO Radiador 360mm 3x120mm AM4",
        "Cooler DeepCool LS720 AIO Radiador 240mm 2x120mm AM4",
    );

    assert_eq!(result.decision, MatchDecision::Rejected);

    assert!(matches!(
        result.specification_match,
        SpecificationMatch::Incompatible(_)
    ));
}

#[test]
fn cooling_requests_review_when_specifications_are_missing() {
    println!(
        "Similitud: {}",
        name_similarity(
            "Cooler DeepCool AIO Radiador 240mm 2x120mm AM4",
            "Cooler DeepCool AIO Radiador 240mm"
        )
    );

    println!(
        "Categorías primero: {:?}",
        detect_categories("Cooler DeepCool AIO Radiador 240mm 2x120mm AM4")
    );

    println!(
        "Categorías segundo: {:?}",
        detect_categories("Cooler DeepCool AIO Radiador 240mm")
    );

    let result = process_products(
        "Cooler DeepCool AIO Radiador 240mm 2x120mm AM4",
        "Cooler DeepCool AIO Radiador 240mm",
    );

    println!("{:#?}", result);

    assert_eq!(
        result.specification_match,
        SpecificationMatch::Indeterminate
    );

    assert_eq!(result.decision, MatchDecision::Review);
}
