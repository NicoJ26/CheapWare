
use crate::normalizer::normalize_name;

/// Marcas conocidas para la primera versión.
const BRANDS: &[&str] = &[
    "bosch",
    "makita",
    "dewalt",
    "black decker",
    "stanley",
    "einhell",
    "milwaukee",
    "metabo",
    "lenovo",
    "samsung",
    "lg",
    "asus",
    "acer",
    "hp",
    "dell",
    "kingston",
    "logitech",
];

/// Categorías generales de productos.
const CATEGORIES: &[(&str, &[&str])] = &[
    ("taladro", &["taladro", "atornillador", "rotomartillo"]),
    ("amoladora", &["amoladora", "esmeriladora"]),
    ("monitor", &["monitor", "pantalla"]),
    ("notebook", &["notebook", "laptop", "computadora portatil"]),
    ("telefono", &["celular", "telefono", "smartphone"]),
    ("ssd", &["ssd", "unidad de estado solido"]),
    ("disco rigido", &["disco rigido", "hdd"]),
    ("memoria ram", &["memoria ram", "ram"]),
    ("teclado", &["teclado"]),
    ("mouse", &["mouse", "raton"]),
    ("amoladora", &["amoladora", "esmeriladora"]),
    ("pintura", &["pintura", "latex"]),
    ("enduido", &["enduido"]),
    ("cable", &["cable", "conductor electrico"]),
    ("disyuntor", &["disyuntor"]),
];

fn contains_term(name: &str, term: &str) -> bool {
    format!(" {name} ").contains(&format!(" {term} "))
}

/// Devuelve la marca reconocida, si existe.
fn detect_brand(name: &str) -> Option<&'static str> {
    let normalized = normalize_name(name);

    BRANDS.iter().copied().find(|brand| {
        contains_term(&normalized, brand)
    })
}

/// Devuelve la categoría reconocida, si existe.
fn detect_category(name: &str) -> Option<&'static str> {
    let normalized = normalize_name(name);

    CATEGORIES.iter().find_map(|(category, terms)| {
        terms.iter().any(|term| contains_term(&normalized, term))
            .then_some(*category)
    })
}

/// Comprueba si ambos productos tienen marcas conocidas diferentes.
pub(crate) fn has_conflicting_brand(first: &str, second: &str) -> bool {
    match (detect_brand(first), detect_brand(second)) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    }
}

/// Comprueba si ambos productos pertenecen a categorías diferentes.
pub(crate) fn has_conflicting_category(first: &str, second: &str) -> bool {
    match (detect_category(first), detect_category(second)) {
        (Some(a), Some(b)) => a != b,
        _ => false,
    }
}
