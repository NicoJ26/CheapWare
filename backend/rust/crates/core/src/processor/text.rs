
use crate::normalizer::normalize_name;
use regex::Regex;
use std::sync::LazyLock;

/// Detecta capacidades expresadas en unidades decimales y binarias.
static CAPACITY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b\d+(?:[.,]\d+)?\s*(?:kib|mib|gib|tib|kb|mb|gb|tb)\b"
    )
    .unwrap()
});

/// Detecta familias de productos con identificadores de modelo.
static MODEL_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(ideapad|thinkpad|galaxy|gsb)\s*-?\s*([a-z]?\d+[a-z]?)\b"
    )
    .unwrap()
});

/// Comprueba si dos productos tienen identificadores de modelo diferentes.
pub(crate) fn has_conflicting_model(first: &str, second: &str) -> bool {
    let first = normalize_name(first);
    let second = normalize_name(second);

    let first_model = MODEL_REGEX.captures(&first);
    let second_model = MODEL_REGEX.captures(&second);

    match (first_model, second_model) {
        (Some(a), Some(b)) => {
            let first_family = a.get(1).unwrap().as_str();
            let second_family = b.get(1).unwrap().as_str();

            let first_id = a.get(2).unwrap().as_str();
            let second_id = b.get(2).unwrap().as_str();

            first_family == second_family && first_id != second_id
        }
        _ => false,
    }
}

/// Calcula la similitud entre dos nombres de productos.
///
/// Devuelve un valor entre 0 y 100.
/// Ignora las capacidades porque se comparan por separado.
/// El orden de las palabras no afecta el resultado.
pub fn name_similarity(first: &str, second: &str) -> u8 {
    let first = normalize_name(first);
    let second = normalize_name(second);

    if first.is_empty() || second.is_empty() {
        return 0;
    }

    // Quitamos las capacidades para no penalizar diferencias
    // de escritura que ya resuelve el normalizador técnico.
    let first = CAPACITY_REGEX.replace_all(&first, " ");
    let second = CAPACITY_REGEX.replace_all(&second, " ");

    let mut first_words: Vec<&str> =
        first.split_whitespace().collect();

    let mut second_words: Vec<&str> =
        second.split_whitespace().collect();

    first_words.sort_unstable();
    second_words.sort_unstable();

    let first = first_words.join(" ");
    let second = second_words.join(" ");

    if first.is_empty() || second.is_empty() {
        return 0;
    }

    let first_chars: Vec<char> = first.chars().collect();
    let second_chars: Vec<char> = second.chars().collect();

    let max_length = first_chars.len().max(second_chars.len());

    let distance = levenshtein_distance(
        &first_chars,
        &second_chars
    );

    let similarity =
        (1.0 - distance as f64 / max_length as f64) * 100.0;

    similarity.round().clamp(0.0, 100.0) as u8
}

/// Calcula la distancia de Levenshtein entre dos cadenas.
fn levenshtein_distance(first: &[char], second: &[char]) -> usize {
    let mut previous: Vec<usize> = (0..=second.len()).collect();
    let mut current = vec![0; second.len() + 1];

    for (i, first_char) in first.iter().enumerate() {
        current[0] = i + 1;

        for (j, second_char) in second.iter().enumerate() {
            let cost = if first_char == second_char {
                0
            } else {
                1
            };

            current[j + 1] = (previous[j + 1] + 1)
                .min(current[j] + 1)
                .min(previous[j] + cost);
        }

        std::mem::swap(&mut previous, &mut current);
    }

    previous[second.len()]
}
