use regex::Regex;
use std::sync::LazyLock;

/// Caracteristicas tecnicas extraidas del nombre de un producto.
#[derive(Debug, Default, PartialEq)]
pub struct ProductSpecifications {
    /// Tamano de pantalla en pulgadas.
    pub screen_inches: Option<f32>,

    /// Capacidades encontradas, conservando sus unidades.
    pub capacities: Vec<String>,

    /// Frecuencias encontradas.
    pub frequencies_hz: Vec<u32>,

    /// Resolucion de pantalla.
    pub resolution: Option<String>,

    /// Generacion de memoria RAM..
    pub memory_type: Option<String>,

    /// Interfaces de almacenamiento detectadas.
    pub storage_interfaces: Vec<String>,
}

/// Extrae las especificaciones tecnicas de un nombre.
pub fn extract_specifications(name: &str) -> ProductSpecifications {
    let normalized = name.to_lowercase();

    let mut specs = ProductSpecifications::default();

    // Tamano de pantalla.
    static SCREEN_SIZE: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r#"(?i)\b(\d{1,2}(?:[.,]\d+)?)\s*(?:"|″|''|pulgadas|pulg)"#
        ).unwrap()
    });


    // Tamano de pantalla.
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
    } else if Regex::new(r"(?i)\bhd\b").unwrap().is_match(&normalized) {
        specs.resolution = Some("hd".to_string());
    }

    // Capacidades: GB, TB, MB.
    static CAPACITY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b\d+(?:[.,]\d+)?\s*(?:gb|tb|mb)\b").unwrap()
    });

    specs.capacities = CAPACITY
        .find_iter(&normalized)
        .map(|m| m.as_str().replace(' ', "").to_lowercase())
        .collect();

    // Frecuencias en Hz.
    static FREQUENCY: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(\d+)\s*hz\b").unwrap()
    });

    specs.frequencies_hz = FREQUENCY
        .captures_iter(&normalized)
        .filter_map(|c| c.get(1)?.as_str().parse::<u32>().ok())
        .collect();

    // Resoluciones.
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
    } else if normalized.contains("hd") {
        specs.resolution = Some("hd".to_string());
    }

    // Generacion de memoria RAM.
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
