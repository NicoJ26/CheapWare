use super::{
    extract_specifications,
    normalize_name,
    ProductSpecifications,
};

#[test]
fn converts_to_lowercase() {
    assert_eq!(
        normalize_name("MONITOR ASUS IPS"),
        "monitor asus ips"
    );
}

#[test]
fn removes_extra_spaces() {
    assert_eq!(
        normalize_name("  ASUS PRIME B450  "),
        "asus prime b450"
    );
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
fn extracts_capacities() {
    let specs = extract_specifications("SSD Kingston 1TB");
    assert_eq!(specs.capacities, vec!["1tb"]);
}

#[test]
fn normalizes_decimal_inches() {
    assert_eq!(
        normalize_name("Monitor LG 23,8\""),
        "monitor lg 23,8 pulgadas"
    );
}

#[test]
fn extracts_multiple_capacities() {
    let specs = extract_specifications("RTX 4060 8GB DDR5 1TB");

    assert_eq!(specs.capacities, vec!["8gb", "1tb"]);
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
