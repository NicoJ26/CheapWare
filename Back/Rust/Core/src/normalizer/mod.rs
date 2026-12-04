/// Modulo encargado de normalizar el nombre de un producto para facilitar su comparación.

pub fn normalize_name(name: &str) -> String {
    name.to_lowercase()
        .replace("á", "a")
        .replace("é", "e")
        .replace("í", "i")
        .replace("ó", "o")
        .replace("ú", "u")
        .replace("ü", "u")
        .replace("ñ", "n")
        .replace("´´", " pulgadas")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::normalize_name;

    #[test]
    fn converts_to_lowercase() {
        assert_eq!(
            normalize_name("Monitor 24´´ IPS"),
            "monitor 24 pulgadas ips"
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
    }
}