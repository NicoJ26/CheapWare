
use regex::Regex;
use std::sync::LazyLock;

/// Normaliza el nombre de un producto.
pub fn normalize_name(name: &str) -> String {
    let mut normalized = name.to_lowercase();

    // Normalización de acentos.
    normalized = normalized
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
        .replace('ü', "u")
        .replace('ñ', "n");

    // Normalización de pulgadas.
    static INCHES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(\d+(?:[.,]\d+)?)\s*(?:"|″|''|´´)"#).unwrap()
    });

    normalized = INCHES
        .replace_all(&normalized, "$1 pulgadas")
        .to_string();

    // Eliminación de espacios innecesarios.
    normalized
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
}
