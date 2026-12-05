use super::{
    normalize_name,
    extract_specifications,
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