
use regex::Regex;
use std::sync::LazyLock;

/// Características técnicas extraídas del nombre de un producto.
#[derive(Debug, Default, PartialEq)]
pub struct ProductSpecifications {
    /// Tamaño de pantalla en pulgadas.
    pub screen_inches: Option<f32>,

    /// Capacidades de memoria RAM.
    pub ram_capacities: Vec<u64>,

    /// Capacidades de almacenamiento.
    pub storage_capacities: Vec<u64>,

    /// Capacidades que no pudieron clasificarse.
    pub other_capacities: Vec<u64>,

    /// Frecuencias encontradas, siempre expresadas en Hz
    /// ("3200 MHz" se guarda como 3_200_000_000).
    pub frequencies_hz: Vec<u64>,

    /// Resolución de pantalla.
    pub resolution: Option<String>,

    /// Generación de memoria RAM.
    pub memory_type: Option<String>,

    /// Interfaces de almacenamiento detectadas.
    pub storage_interfaces: Vec<String>,

    /// Capacidades de memoria de video (VRAM).
    pub video_memory_capacities: Vec<u64>,
}

/// Busca la distancia del marcador técnico más cercano.
fn marker_distance(
    context: &str,
    markers: &[&str],
    before_capacity: bool,
) -> Option<usize> {
    markers
        .iter()
        .filter_map(|marker| {
            if before_capacity {
                context.rfind(marker).map(|position| {
                    context[position + marker.len()..]
                        .chars()
                        .count()
                })
            } else {
                context.find(marker).map(|position| {
                    context[..position].chars().count()
                })
            }
        })
        .min()
}


/// Clasifica una capacidad según las palabras técnicas cercanas.
fn classify_capacity(
    name: &str,
    start: usize,
    end: usize,
) -> &'static str {
    let before: String = name[..start]
        .chars()
        .rev()
        .take(32)
        .collect::<Vec<char>>()
        .into_iter()
        .rev()
        .collect();

    let after: String = name[end..]
        .chars()
        .take(32)
        .collect();

    let ram_markers = ["ram", "ddr3", "ddr4", "ddr5"];

    let video_markers = [
        "vram",
        "gddr",
    ];

    let storage_markers = [
        "ssd",
        "hdd",
        "nvme",
        "sata",
        "m.2",
        "disco",
    ];

    let distance = |markers: &[&str]| {
        [
            marker_distance(&before, markers, true),
            marker_distance(&after, markers, false),
        ]
        .into_iter()
        .flatten()
        .min()
    };

    let ram_distance = distance(&ram_markers);
    let video_distance = distance(&video_markers);
    let storage_distance = distance(&storage_markers);

    let candidates = [
        ("ram", ram_distance),
        ("video", video_distance),
        ("storage", storage_distance),
    ];

    let mut closest: Option<(&str, usize)> = None;

    for (category, distance) in candidates {
        if let Some(distance) = distance {
            match closest {
                None => closest = Some((category, distance)),
                Some((_, best_distance)) if distance < best_distance => {
                    closest = Some((category, distance));
                }
                _ => {}
            }
        }
    }

    match closest {
        Some((category, _)) => category,
        None => "other",
    }
}

/// Convierte una capacidad a bytes.
fn capacity_to_bytes(value: &str, unit: &str) -> Option<u64> {
    let number = value.replace(',', ".").parse::<f64>().ok()?;

    let multiplier = match unit.to_lowercase().as_str() {
        "kb" => 1_000_f64,
        "mb" => 1_000_000_f64,
        "gb" => 1_000_000_000_f64,
        "tb" => 1_000_000_000_000_f64,

        "kib" => 1_024_f64,
        "mib" => 1_048_576_f64,
        "gib" => 1_073_741_824_f64,
        "tib" => 1_099_511_627_776_f64,

        _ => return None,
    };

    let bytes = number * multiplier;

    if !bytes.is_finite() || bytes < 0.0 || bytes > u64::MAX as f64 {
        return None;
    }

    Some(bytes.round() as u64)
}

/// Extrae las especificaciones técnicas de un nombre.
pub fn extract_specifications(name: &str) -> ProductSpecifications {
    let normalized = name.to_lowercase();
    let mut specs = ProductSpecifications::default();

    // Tamaño de pantalla.
    static SCREEN_SIZE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?i)\b(\d{1,2}(?:[.,]\d+)?)\s*(?:"|″|''|pulgadas|pulg)"#
        )
        .unwrap()
    });

    if let Some(captures) = SCREEN_SIZE.captures(&normalized) {
        if let Some(value) = captures.get(1) {
            specs.screen_inches = value
                .as_str()
                .replace(',', ".")
                .parse::<f32>()
                .ok();
        }
    }

    // Resoluciones.
    static HD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\bhd\b").unwrap());

    if normalized.contains("full hd")
        || normalized.contains("fhd")
        || normalized.contains("1920x1080")
    {
        specs.resolution = Some("full hd".to_string());
    } else if normalized.contains("qhd")
        || normalized.contains("2k")
        || normalized.contains("2560x1440")
    {
        specs.resolution = Some("qhd".to_string());
    } else if normalized.contains("4k")
        || normalized.contains("uhd")
        || normalized.contains("3840x2160")
    {
        specs.resolution = Some("4k".to_string());
    } else if HD.is_match(&normalized) {
        specs.resolution = Some("hd".to_string());
    }


    // Capacidades: KB, MB, GB, TB y unidades binarias.
    static CAPACITY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?i)\b(\d+(?:[.,]\d+)?)\s*(kib|mib|gib|tib|kb|mb|gb|tb)\b"
        ).unwrap()
    });

    for captures in CAPACITY.captures_iter(&normalized) {
        let Some(number) = captures.get(1) else {
            continue;
        };

        let Some(unit) = captures.get(2) else {
            continue;
        };

        let Some(bytes) = capacity_to_bytes(
            number.as_str(),
            unit.as_str(),
        ) else {
            continue;
        };

        let Some(found) = captures.get(0) else {
            continue;
        };

        match classify_capacity(
            &normalized,
            found.start(),
            found.end(),
        ) {
            "ram" => specs.ram_capacities.push(bytes),
            "video" => specs.video_memory_capacities.push(bytes),
            "storage" => specs.storage_capacities.push(bytes),
            _ => specs.other_capacities.push(bytes),
        }
    }

    // Ordenar las capacidades para comparar sin depender
    // del orden en que aparecen en el nombre del producto.
    specs.ram_capacities.sort_unstable();
    specs.video_memory_capacities.sort_unstable();
    specs.storage_capacities.sort_unstable();
    specs.other_capacities.sort_unstable();


    // Frecuencias: Hz, kHz, MHz y GHz, convertidas a Hz.
    static FREQUENCY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(\d+(?:[.,]\d+)?)\s*(ghz|mhz|khz|hz)\b").unwrap()
    });

    for captures in FREQUENCY.captures_iter(&normalized) {
        let (Some(number), Some(unit)) = (captures.get(1), captures.get(2))
        else {
            continue;
        };

        let Ok(value) = number.as_str().replace(',', ".").parse::<f64>()
        else {
            continue;
        };

        let multiplier = match unit.as_str().to_lowercase().as_str() {
            "ghz" => 1_000_000_000_f64,
            "mhz" => 1_000_000_f64,
            "khz" => 1_000_f64,
            _ => 1_f64,
        };

        specs.frequencies_hz.push((value * multiplier).round() as u64);
    }

    // Ordenar para comparar sin depender del orden en el nombre.
    specs.frequencies_hz.sort_unstable();

    // Generación de memoria RAM.
    static MEMORY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\bddr[345]\b").unwrap()
    });

    if let Some(found) = MEMORY.find(&normalized) {
        specs.memory_type = Some(found.as_str().to_lowercase());
    }

    // Interfaces de almacenamiento.
    for interface in ["nvme", "m.2", "sata"] {
        if normalized.contains(interface) {
            specs.storage_interfaces.push(interface.to_string());
        }
    }

    specs
}
