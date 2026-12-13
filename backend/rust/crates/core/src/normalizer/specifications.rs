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

    /// Potencia eléctrica en watts (W).
    pub power_watts: Option<u64>,

    /// Socket del procesador compatible con la motherboard.
    pub socket: Option<String>,

    /// Formato físico de la motherboard.
    pub form_factor: Option<String>,

    /// Tecnología de almacenamiento: SSD o HDD.
    pub storage_type: Option<String>,

    /// Formato físico de la unidad: M.2, 2.5 o 3.5 pulgadas.
    pub storage_form_factor: Option<String>,

    /// Tecnología de refrigeración: aire o líquida.
    pub cooling_type: Option<String>,

    /// Tamaños de ventiladores en milímetros.
    pub fan_sizes_mm: Vec<u64>,

    /// Tamaños de radiadores en milímetros.
    pub radiator_sizes_mm: Vec<u64>,

    /// Cantidad de ventiladores.
    pub fan_count: Option<u64>,

    /// Sockets compatibles con el sistema de refrigeración.
    pub supported_sockets: Vec<String>,
}

/// Busca la distancia del marcador técnico más cercano.
fn marker_distance(context: &str, markers: &[&str], before_capacity: bool) -> Option<usize> {
    markers
        .iter()
        .filter_map(|marker| {
            if before_capacity {
                context
                    .rfind(marker)
                    .map(|position| context[position + marker.len()..].chars().count())
            } else {
                context
                    .find(marker)
                    .map(|position| context[..position].chars().count())
            }
        })
        .min()
}

/// Clasifica una capacidad según las palabras técnicas cercanas.
fn classify_capacity(name: &str, start: usize, end: usize) -> &'static str {
    let before: String = name[..start]
        .chars()
        .rev()
        .take(32)
        .collect::<Vec<char>>()
        .into_iter()
        .rev()
        .collect();

    let after: String = name[end..].chars().take(32).collect();

    let ram_markers = ["ram", "ddr3", "ddr4", "ddr5"];

    let video_markers = ["vram", "gddr", "geforce", "rtx", "gtx", "radeon"];

    let storage_markers = ["ssd", "hdd", "nvme", "sata", "m.2", "disco"];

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
        Regex::new(r#"(?i)\b(\d{1,2}(?:[.,]\d+)?)\s*(?:"|″|''|pulgadas|pulg)"#).unwrap()
    });

    if let Some(captures) = SCREEN_SIZE.captures(&normalized) {
        if let Some(value) = captures.get(1) {
            specs.screen_inches = value.as_str().replace(',', ".").parse::<f32>().ok();
        }
    }

    // Resoluciones.
    static HD: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bhd\b").unwrap());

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
        Regex::new(r"(?i)\b(\d+(?:[.,]\d+)?)\s*(kib|mib|gib|tib|kb|mb|gb|tb)\b").unwrap()
    });

    for captures in CAPACITY.captures_iter(&normalized) {
        let Some(number) = captures.get(1) else {
            continue;
        };

        let Some(unit) = captures.get(2) else {
            continue;
        };

        let Some(bytes) = capacity_to_bytes(number.as_str(), unit.as_str()) else {
            continue;
        };

        let Some(found) = captures.get(0) else {
            continue;
        };

        match classify_capacity(&normalized, found.start(), found.end()) {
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
    static FREQUENCY: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(\d+(?:[.,]\d+)?)\s*(ghz|mhz|khz|hz)\b").unwrap());

    for captures in FREQUENCY.captures_iter(&normalized) {
        let (Some(number), Some(unit)) = (captures.get(1), captures.get(2)) else {
            continue;
        };

        let Ok(value) = number.as_str().replace(',', ".").parse::<f64>() else {
            continue;
        };

        let multiplier = match unit.as_str().to_lowercase().as_str() {
            "ghz" => 1_000_000_000_f64,
            "mhz" => 1_000_000_f64,
            "khz" => 1_000_f64,
            _ => 1_f64,
        };

        specs
            .frequencies_hz
            .push((value * multiplier).round() as u64);
    }

    // Potencia eléctrica: watts (W).
    static POWER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\b(\d{2,4})\s*w\b").unwrap());

    if let Some(captures) = POWER.captures(&normalized) {
        if let Some(value) = captures.get(1) {
            specs.power_watts = value.as_str().parse::<u64>().ok();
        }
    }

    // Ordenar para comparar sin depender del orden en el nombre.
    specs.frequencies_hz.sort_unstable();

    // Generación de memoria RAM.
    static MEMORY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bddr[345]\b").unwrap());

    if let Some(found) = MEMORY.find(&normalized) {
        specs.memory_type = Some(found.as_str().to_lowercase());
    }

    // Protocolos e interfaces de almacenamiento.
    for interface in ["nvme", "sata"] {
        if normalized.contains(interface) {
            specs.storage_interfaces.push(interface.to_string());
        }
    }

    // Tecnología de almacenamiento.
    if normalized.contains("ssd") || normalized.contains("solid state drive") {
        specs.storage_type = Some("ssd".to_string());
    } else if normalized.contains("hdd")
        || normalized.contains("hard disk")
        || normalized.contains("disco rigido")
        || normalized.contains("disco duro")
    {
        specs.storage_type = Some("hdd".to_string());
    }

    // Formato físico de almacenamiento.
    static M2: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)\bm\.2\b").unwrap());

    static DRIVE_SIZE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"(?i)\b(2[.,]5|3[.,]5)\s*(?:"|''|pulgadas|pulg|inch(?:es)?)"#).unwrap()
    });

    if M2.is_match(&normalized) {
        specs.storage_form_factor = Some("m.2".to_string());
    } else if let Some(captures) = DRIVE_SIZE.captures(&normalized) {
        if let Some(value) = captures.get(1) {
            specs.storage_form_factor = Some(value.as_str().replace(',', "."));
        }
    }

    // Socket de motherboard.
    static SOCKET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(am[45]|tr4|s?trx4|lga\s*1700|lga\s*1200|lga\s*1151|lga\s*1851)\b")
            .unwrap()
    });

    if let Some(found) = SOCKET.find(&normalized) {
        specs.socket = Some(found.as_str().to_lowercase().replace(' ', ""));
    }

    // Formato físico de motherboard.
    if normalized.contains("micro-atx")
        || normalized.contains("micro atx")
        || normalized.contains("matx")
    {
        specs.form_factor = Some("micro-atx".to_string());
    } else if normalized.contains("mini-itx") || normalized.contains("mini itx") {
        specs.form_factor = Some("mini-itx".to_string());
    } else if normalized.contains("atx") {
        specs.form_factor = Some("atx".to_string());
    }

    // Tipo de refrigeración.
    if [
        "aio",
        "water cooling",
        "liquid cooling",
        "refrigeracion liquida",
        "refrigeración líquida",
    ]
    .iter()
    .any(|term| normalized.contains(term))
    {
        specs.cooling_type = Some("liquida".to_string());
    } else if [
        "air cooler",
        "air cooling",
        "refrigeracion por aire",
        "refrigeración por aire",
    ]
    .iter()
    .any(|term| normalized.contains(term))
    {
        specs.cooling_type = Some("aire".to_string());
    }

    // Ventiladores: formatos como 3x120mm.
    static FAN_MULTIPLIED: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(\d+)\s*x\s*(\d{2,3})\s*mm\b").unwrap());

    for captures in FAN_MULTIPLIED.captures_iter(&normalized) {
        let (Some(count), Some(size)) = (captures.get(1), captures.get(2)) else {
            continue;
        };

        if let (Ok(count), Ok(size)) = (count.as_str().parse::<u64>(), size.as_str().parse::<u64>())
        {
            specs.fan_count = Some(count);
            specs.fan_sizes_mm.push(size);
        }
    }

    // Tamaño de ventilador cuando está indicado explícitamente.
    static FAN_BEFORE_SIZE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:fan|fans|ventilador|ventiladores)\s*(?:de\s*)?(\d{2,3})\s*mm\b")
            .unwrap()
    });

    static SIZE_BEFORE_FAN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(\d{2,3})\s*mm\s*(?:fan|fans|ventilador|ventiladores)\b").unwrap()
    });

    for captures in FAN_BEFORE_SIZE
        .captures_iter(&normalized)
        .chain(SIZE_BEFORE_FAN.captures_iter(&normalized))
    {
        if let Some(size) = captures
            .get(1)
            .and_then(|value| value.as_str().parse().ok())
        {
            specs.fan_sizes_mm.push(size);
        }
    }

    // Cantidad de ventiladores indicada por separado.
    static FAN_COUNT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)\b(\d+)\s*(?:fans|ventiladores)\b").unwrap());

    if specs.fan_count.is_none() {
        if let Some(captures) = FAN_COUNT.captures(&normalized) {
            specs.fan_count = captures
                .get(1)
                .and_then(|value| value.as_str().parse().ok());
        }
    }

    // Tamaño de radiador: requiere una referencia explícita al radiador.
    static RADIATOR_SIZE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(?:radiador|radiator)\s*(?:de\s*)?(\d{3})\s*mm\b").unwrap()
    });

    for captures in RADIATOR_SIZE.captures_iter(&normalized) {
        if let Some(size) = captures
            .get(1)
            .and_then(|value| value.as_str().parse().ok())
        {
            specs.radiator_sizes_mm.push(size);
        }
    }

    // Sockets compatibles con el sistema de refrigeración.
    static COOLING_SOCKET: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(am[45]|tr4|s?trx4|lga\s*1700|lga\s*1200|lga\s*1151|lga\s*1851)\b")
            .unwrap()
    });

    for found in COOLING_SOCKET.find_iter(&normalized) {
        specs
            .supported_sockets
            .push(found.as_str().to_lowercase().replace(' ', ""));
    }

    specs.fan_sizes_mm.sort_unstable();
    specs.fan_sizes_mm.dedup();

    specs.radiator_sizes_mm.sort_unstable();
    specs.radiator_sizes_mm.dedup();

    specs.supported_sockets.sort_unstable();
    specs.supported_sockets.dedup();

    specs
}
