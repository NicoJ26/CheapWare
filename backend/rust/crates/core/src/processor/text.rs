use crate::normalizer::normalize_name;
use regex::Regex;
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// Detecta capacidades expresadas en unidades decimales y binarias.
static CAPACITY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b\d+(?:[.,]\d+)?\s*(?:kib|mib|gib|tib|kb|mb|gb|tb|ghz|mhz|khz|hz|w|kw|v|mv|a|ma|rpm|nm|bar|psi|pulgadas|pulg|mm|cm|m)\b|\b\d+\s*x\s*\d+\s*mm\b|\b(?:am4|am5|tr4|strx4|lga\s*\d{4})\b"
    ).unwrap()
});

/// Medidas que no identifican un modelo: capacidades, frecuencias,
/// pulgadas y resoluciones (por ejemplo "16 gb", "3200mhz", "1920x1080").
static SPEC_TEXT_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b\d+(?:[.,]\d+)?\s*(?:kib|mib|gib|tib|kb|mb|gb|tb|ghz|mhz|khz|hz|w|kw|v|mv|a|ma|rpm|nm|bar|psi|pulgadas|pulg|mm|cm|m)\b|\b\d{3,4}\s*x\s*\d{3,4}\b"
    )
    .unwrap()
});

/// Separa familias pegadas a su número ("rtx4060" -> "rtx 4060").
static GLUED_FAMILY_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b(ideapad|thinkpad|rtx|gtx|rx)\s*-?\s*([a-z]?\d)").unwrap());

/// Una palabra o un número con letras y dígitos mezclados ("12400f").
static TOKEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[a-z0-9]+(?:\.[a-z0-9]+)*").unwrap());

/// Tokens con dígitos que describen una especificación, no un modelo.
static IGNORED_TOKEN_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(?:lp|g)?ddr\d+x?|m\.?2|pcie\d*|gen\d|\d{1,2}k|\d{3,4}[pi])$").unwrap()
});

/// Sufijos que cambian el producto cuando siguen al número de modelo
/// ("rtx 4060 ti", "rx 6600 xt", "rtx 4070 super").
const VARIANT_WORDS: &[&str] = &["ti", "super", "xt", "xtx", "gre", "x3d"];

/// Identificadores de modelo y sufijos de variante de un nombre.
fn model_tokens(name: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let normalized = normalize_name(name);
    let text = GLUED_FAMILY_REGEX.replace_all(&normalized, "$1 $2");
    let text = SPEC_TEXT_REGEX.replace_all(&text, " ");

    let mut ids = BTreeSet::new();
    let mut variants = BTreeSet::new();
    let mut after_id = false;

    for found in TOKEN_REGEX.find_iter(&text) {
        let token = found.as_str();

        if token.chars().any(|c| c.is_ascii_digit()) {
            if IGNORED_TOKEN_REGEX.is_match(token) {
                continue;
            }

            ids.insert(token.to_string());
            after_id = true;
        } else if after_id && VARIANT_WORDS.contains(&token) {
            variants.insert(token.to_string());
        } else {
            after_id = false;
        }
    }

    (ids, variants)
}

/// Comprueba si dos productos tienen identificadores de modelo diferentes.
///
/// Un identificador es cualquier token con dígitos ("4060", "12400f",
/// "24mk400h"). Hay conflicto cuando ninguno de los dos conjuntos
/// contiene al otro, o cuando los sufijos de variante (ti, super, xt...)
/// no coinciden. Si un nombre no trae identificadores no se puede decidir
/// y no se considera conflicto.
pub(crate) fn has_conflicting_model(first: &str, second: &str) -> bool {
    let (first_ids, first_variants) = model_tokens(first);
    let (second_ids, second_variants) = model_tokens(second);

    if first_ids.is_empty() || second_ids.is_empty() {
        return false;
    }

    let ids_conflict = !first_ids.is_subset(&second_ids) && !second_ids.is_subset(&first_ids);

    ids_conflict || first_variants != second_variants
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

    let mut first_words: Vec<&str> = first.split_whitespace().collect();

    let mut second_words: Vec<&str> = second.split_whitespace().collect();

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

    let distance = levenshtein_distance(&first_chars, &second_chars);

    let similarity = (1.0 - distance as f64 / max_length as f64) * 100.0;

    similarity.round().clamp(0.0, 100.0) as u8
}

/// Calcula la distancia de Levenshtein entre dos cadenas.
fn levenshtein_distance(first: &[char], second: &[char]) -> usize {
    let mut previous: Vec<usize> = (0..=second.len()).collect();
    let mut current = vec![0; second.len() + 1];

    for (i, first_char) in first.iter().enumerate() {
        current[0] = i + 1;

        for (j, second_char) in second.iter().enumerate() {
            let cost = if first_char == second_char { 0 } else { 1 };

            current[j + 1] = (previous[j + 1] + 1)
                .min(current[j] + 1)
                .min(previous[j] + cost);
        }

        std::mem::swap(&mut previous, &mut current);
    }

    previous[second.len()]
}
