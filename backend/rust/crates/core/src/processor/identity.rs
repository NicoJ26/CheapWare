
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
    "intel",
    "amd",
    "nvidia",
    "gigabyte",
    "msi",
    "asrock",
    "asustek",
    "corsair",
    "hyperx",
    "crucial",
    "western digital",
    "seagate",
    "cooler master",
    "thermaltake",
    "seasonic",
    "evga",
    "nzxt",
    "razer",
    "redragon",
    "noga",
];

/// Categorías de hardware y software para PC.
const CATEGORIES: &[(&str, &[&str])] = &[
    // Procesadores.
    ("procesador", &[
        "procesador",
        "cpu",
    ]),

    // Placas de video.
    ("placa de video", &[
        "placa de video",
        "tarjeta grafica",
        "gpu",
        "geforce",
        "radeon",
    ]),

    // Memorias RAM.
    ("memoria ram", &[
        "memoria ram",
        "ram",
    ]),

    // Almacenamiento.
    ("almacenamiento", &[
        "ssd",
        "hdd",
        "disco rigido",
        "disco duro",
        "nvme",
        "unidad de estado solido",
    ]),

    // Motherboards.
    ("motherboard", &[
        "motherboard",
        "placa madre",
        "placa base",
    ]),

    // Monitores.
    ("monitor", &[
        "monitor",
        "pantalla",
    ]),

    // Fuentes de alimentación.
    ("fuente", &[
        "fuente de alimentacion",
        "fuente atx",
        "fuente sfx",
        "power supply",
    ]),

    // Refrigeración.
    ("refrigeracion", &[
        "cooler",
        "disipador",
        "refrigeracion liquida",
    ]),

    // Gabinetes.
    ("gabinete", &[
        "gabinete",
        "case",
    ]),

    // Periféricos.
    ("teclado", &[
        "teclado",
    ]),
    ("mouse", &[
        "mouse",
        "raton",
    ]),
    ("auriculares", &[
        "auriculares",
        "headset",
    ]),

    // Software.
    ("sistema operativo", &[
        "windows",
        "linux",
        "sistema operativo",
    ]),
    ("antivirus", &[
        "antivirus",
        "seguridad informatica",
    ]),
    ("software", &[
        "software",
        "licencia digital",
        "suite ofimatica",
    ]),
];

fn contains_term(name: &str, term: &str) -> bool {
    format!(" {name} ").contains(&format!(" {term} "))
}

/// Devuelve todas las marcas reconocidas en un producto.
pub(crate) fn detect_brands(name: &str) -> Vec<&'static str> {
    let normalized = normalize_name(name);

    BRANDS
        .iter()
        .copied()
        .filter(|brand| contains_term(&normalized, brand))
        .collect()
}

/// Devuelve todas las categorías reconocidas en un producto.
pub(crate) fn detect_categories(name: &str) -> Vec<&'static str> {
    let normalized = normalize_name(name);

    CATEGORIES
        .iter()
        .filter_map(|(category, terms)| {
            terms
                .iter()
                .any(|term| contains_term(&normalized, term))
                .then_some(*category)
        })
        .collect()
}

/// Comprueba si dos productos tienen marcas conocidas diferentes.
pub(crate) fn has_conflicting_brand(first: &str, second: &str) -> bool {
    let first_brands = detect_brands(first);
    let second_brands = detect_brands(second);

    if first_brands.is_empty() || second_brands.is_empty() {
        return false;
    }

    !first_brands
        .iter()
        .any(|brand| second_brands.contains(brand))
}

/// Comprueba si dos productos pertenecen a categorías diferentes.
pub(crate) fn has_conflicting_category(first: &str, second: &str) -> bool {
    let first_categories = detect_categories(first);
    let second_categories = detect_categories(second);

    if first_categories.is_empty() || second_categories.is_empty() {
        return false;
    }

    !first_categories
        .iter()
        .any(|category| second_categories.contains(category))
}
