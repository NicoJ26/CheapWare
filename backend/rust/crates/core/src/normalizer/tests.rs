use super::{ProductSpecifications, extract_specifications, normalize_name};

#[test]
fn converts_to_lowercase() {
    assert_eq!(normalize_name("MONITOR ASUS IPS"), "monitor asus ips");
}

#[test]
fn removes_extra_spaces() {
    assert_eq!(normalize_name("  ASUS PRIME B450  "), "asus prime b450");
}

#[test]
fn normalizes_accents() {
    assert_eq!(
        normalize_name("Teclado retroiluminado NOGA"),
        "teclado retroiluminado noga"
    );

    assert_eq!(
        normalize_name("Placa Gráfica GeForce"),
        "placa grafica geforce"
    );
}

#[test]
fn extracts_screen_size() {
    let specs = extract_specifications("Monitor Samsung 27 pulgadas");
    assert_eq!(specs.screen_inches, Some(27.0));
}

#[test]
fn extracts_storage_capacity() {
    let specs = extract_specifications("SSD Kingston 1TB");

    assert_eq!(specs.storage_capacities, vec![1_000_000_000_000]);
}

#[test]
fn normalizes_decimal_inches() {
    assert_eq!(
        normalize_name("Monitor LG 23,8\""),
        "monitor lg 23,8 pulgadas"
    );
}

#[test]
fn extracts_ram_and_storage_capacities() {
    let specs = extract_specifications("Notebook Lenovo 16GB DDR4 SSD 512GB");

    assert_eq!(specs.ram_capacities, vec![16_000_000_000]);

    assert_eq!(specs.storage_capacities, vec![512_000_000_000]);

    assert!(specs.other_capacities.is_empty());
}

#[test]
fn keeps_unclassified_capacities_separate() {
    let specs = extract_specifications("Producto generico 8GB");

    assert_eq!(specs.other_capacities, vec![8_000_000_000]);

    assert!(specs.video_memory_capacities.is_empty());
}

#[test]
fn extracts_refresh_rate() {
    let specs = extract_specifications("Monitor Gamer 144Hz");

    assert_eq!(specs.frequencies_hz, vec![144]);
}

#[test]
fn extracts_resolutions() {
    assert_eq!(
        extract_specifications("Monitor HD").resolution,
        Some("hd".to_string())
    );

    assert_eq!(
        extract_specifications("Monitor Full HD").resolution,
        Some("full hd".to_string())
    );

    assert_eq!(
        extract_specifications("Monitor QHD").resolution,
        Some("qhd".to_string())
    );

    assert_eq!(
        extract_specifications("Monitor 4K UHD").resolution,
        Some("4k".to_string())
    );
}

#[test]
fn extracts_ram_generations() {
    assert_eq!(
        extract_specifications("Notebook 8GB DDR3").memory_type,
        Some("ddr3".to_string())
    );

    assert_eq!(
        extract_specifications("Notebook 16GB DDR4").memory_type,
        Some("ddr4".to_string())
    );

    assert_eq!(
        extract_specifications("Notebook 32GB DDR5").memory_type,
        Some("ddr5".to_string())
    );
}

#[test]
fn does_not_detect_hd_inside_other_words() {
    assert_eq!(
        extract_specifications("Producto con tecnología avanzada"),
        ProductSpecifications::default()
    );
}

#[test]
fn detects_video_memory() {
    let specs = extract_specifications("Placa de video RTX 4060 8GB GDDR6");

    assert_eq!(specs.video_memory_capacities, vec![8_000_000_000]);

    assert!(specs.ram_capacities.is_empty());
    assert!(specs.storage_capacities.is_empty());
}

#[test]
fn separates_ram_video_memory_and_storage() {
    let specs = extract_specifications("PC 16GB DDR4 RTX 4060 8GB GDDR6 SSD 1TB");

    assert_eq!(specs.ram_capacities, vec![16_000_000_000]);

    assert_eq!(specs.video_memory_capacities, vec![8_000_000_000]);

    assert_eq!(specs.storage_capacities, vec![1_000_000_000_000]);

    assert!(specs.other_capacities.is_empty());
}

#[test]
fn normalizes_equivalent_decimal_capacities() {
    let one_tb = extract_specifications("SSD 1TB");
    let thousand_gb = extract_specifications("SSD 1000GB");

    assert_eq!(one_tb.storage_capacities, thousand_gb.storage_capacities);
}

#[test]
fn normalizes_decimal_capacity_values() {
    let specs = extract_specifications("SSD 1.5TB");

    assert_eq!(specs.storage_capacities, vec![1_500_000_000_000]);
}

#[test]
fn recognizes_binary_capacity_units() {
    let specs = extract_specifications("SSD 1GiB");

    assert_eq!(specs.storage_capacities, vec![1_073_741_824]);
}

#[test]
fn normalizes_ram_and_video_memory() {
    let specs = extract_specifications("PC 16GB DDR4 RTX 4060 8GB GDDR6");

    assert_eq!(specs.ram_capacities, vec![16_000_000_000]);

    assert_eq!(specs.video_memory_capacities, vec![8_000_000_000]);
}

#[test]
fn extracts_memory_frequency_in_mhz() {
    let specs = extract_specifications("Memoria RAM Kingston Fury 16GB DDR4 3200MHz");

    assert_eq!(specs.frequencies_hz, vec![3_200_000_000]);
}

#[test]
fn extracts_frequency_with_space_and_decimals() {
    assert_eq!(
        extract_specifications("Procesador 3,6 GHz").frequencies_hz,
        vec![3_600_000_000]
    );

    assert_eq!(
        extract_specifications("Memoria DDR5 6000 MHz").frequencies_hz,
        vec![6_000_000_000]
    );
}

#[test]
fn frequencies_in_different_units_are_comparable() {
    assert_eq!(
        extract_specifications("Monitor 144Hz").frequencies_hz,
        vec![144]
    );

    assert_eq!(
        extract_specifications("Memoria 3200MHz").frequencies_hz,
        extract_specifications("Memoria 3200 mhz").frequencies_hz
    );
}

#[test]
fn extracts_motherboard_sockets() {
    assert_eq!(
        extract_specifications("Motherboard ASUS B550 AM4").socket,
        Some("am4".to_string())
    );

    assert_eq!(
        extract_specifications("Motherboard MSI B650 AM5").socket,
        Some("am5".to_string())
    );

    assert_eq!(
        extract_specifications("Motherboard ASUS Z790 LGA 1700").socket,
        Some("lga1700".to_string())
    );
}

#[test]
fn extracts_motherboard_form_factors() {
    assert_eq!(
        extract_specifications("Motherboard ASUS ATX").form_factor,
        Some("atx".to_string())
    );

    assert_eq!(
        extract_specifications("Motherboard ASUS Micro-ATX").form_factor,
        Some("micro-atx".to_string())
    );

    assert_eq!(
        extract_specifications("Motherboard ASUS Mini-ITX").form_factor,
        Some("mini-itx".to_string())
    );
}

#[test]
fn extracts_storage_types() {
    assert_eq!(
        extract_specifications("SSD Kingston 1TB").storage_type,
        Some("ssd".to_string())
    );

    assert_eq!(
        extract_specifications("HDD Seagate 1TB").storage_type,
        Some("hdd".to_string())
    );

    assert_eq!(
        extract_specifications("Disco duro Seagate 2TB").storage_type,
        Some("hdd".to_string())
    );
}

#[test]
fn extracts_storage_form_factors() {
    assert_eq!(
        extract_specifications("SSD Kingston M.2 NVMe 1TB").storage_form_factor,
        Some("m.2".to_string())
    );

    assert_eq!(
        extract_specifications("SSD Kingston 2.5 pulgadas SATA").storage_form_factor,
        Some("2.5".to_string())
    );

    assert_eq!(
        extract_specifications("HDD Seagate 3.5 pulgadas SATA").storage_form_factor,
        Some("3.5".to_string())
    );
}

#[test]
fn separates_storage_form_factor_from_interface() {
    let specs = extract_specifications("SSD Kingston M.2 NVMe 1TB");

    assert_eq!(specs.storage_interfaces, vec!["nvme".to_string()]);

    assert_eq!(specs.storage_form_factor, Some("m.2".to_string()));
}

#[test]
fn extracts_cooling_types() {
    assert_eq!(
        extract_specifications("Cooler Master ML240L AIO Water Cooling").cooling_type,
        Some("liquida".to_string())
    );

    assert_eq!(
        extract_specifications("DeepCool Air Cooler").cooling_type,
        Some("aire".to_string())
    );

    assert_eq!(
        extract_specifications("Disipador con refrigeracion por aire").cooling_type,
        Some("aire".to_string())
    );
}

#[test]
fn extracts_fan_sizes_and_count() {
    let specs = extract_specifications("Cooler AIO 3x120mm");

    assert_eq!(specs.fan_count, Some(3));
    assert_eq!(specs.fan_sizes_mm, vec![120]);
}

#[test]
fn extracts_explicit_fan_sizes() {
    let specs = extract_specifications("Air Cooler con 2 ventiladores de 140mm");

    assert_eq!(specs.fan_count, Some(2));
    assert_eq!(specs.fan_sizes_mm, vec![140]);
}

#[test]
fn extracts_radiator_size_without_confusing_fan_size() {
    let specs = extract_specifications("AIO Water Cooling Radiador 360mm");

    assert_eq!(specs.radiator_sizes_mm, vec![360]);
    assert!(specs.fan_sizes_mm.is_empty());
}

#[test]
fn extracts_supported_cooling_sockets() {
    let specs = extract_specifications("AIO Cooler Compatible AM4 AM5 LGA1700 LGA 1851");

    assert_eq!(
        specs.supported_sockets,
        vec![
            "am4".to_string(),
            "am5".to_string(),
            "lga1700".to_string(),
            "lga1851".to_string(),
        ]
    );
}
