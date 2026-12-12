
use crate::normalizer::ProductSpecifications;

/// Resultado de comparar las especificaciones de dos productos.
#[derive(Debug, PartialEq)]
pub enum SpecificationMatch {
    Compatible,
    Incompatible(Vec<String>),
    Indeterminate,
}

/// Compara las especificaciones técnicas de dos productos.
pub fn compare_specifications(
    first: &ProductSpecifications,
    second: &ProductSpecifications,
) -> SpecificationMatch {
    let mut differences = Vec::new();
    let mut missing_information = false;
    let mut compared_information = false;

    // Tamaño de pantalla.
    compare_optional(
        &first.screen_inches,
        &second.screen_inches,
        "Tamaño de pantalla",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Resolución.
    compare_optional(
        &first.resolution,
        &second.resolution,
        "Resolución",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Generación de memoria RAM.
    compare_optional(
        &first.memory_type,
        &second.memory_type,
        "Generación de memoria RAM",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Capacidades de RAM.
    compare_vectors(
        &first.ram_capacities,
        &second.ram_capacities,
        "Capacidades de RAM",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Capacidades de almacenamiento.
    compare_vectors(
        &first.storage_capacities,
        &second.storage_capacities,
        "Capacidades de almacenamiento",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Otras capacidades.
    compare_vectors(
        &first.other_capacities,
        &second.other_capacities,
        "Otras capacidades",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Frecuencias.
    compare_vectors(
        &first.frequencies_hz,
        &second.frequencies_hz,
        "Frecuencias",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Interfaces de almacenamiento.
    compare_vectors(
        &first.storage_interfaces,
        &second.storage_interfaces,
        "Interfaces de almacenamiento",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Memoria de video.
    compare_vectors(
        &first.video_memory_capacities,
        &second.video_memory_capacities,
        "Memoria de video",
        &mut differences,
        &mut missing_information,
        &mut compared_information,
    );

    // Si encontramos contradicciones, son incompatibles.
    if !differences.is_empty() {
        SpecificationMatch::Incompatible(differences)
    }
    // Si falta información o no pudimos comparar nada,
    // necesitamos una revisión.
    else if missing_information || !compared_information {
        SpecificationMatch::Indeterminate
    }
    // Tenemos información comparable y no hay diferencias.
    else {
        SpecificationMatch::Compatible
    }
}

/// Compara dos características opcionales.
fn compare_optional<T: PartialEq>(
    first: &Option<T>,
    second: &Option<T>,
    label: &str,
    differences: &mut Vec<String>,
    missing_information: &mut bool,
    compared_information: &mut bool,
) {
    match (first, second) {
        (Some(a), Some(b)) => {
            *compared_information = true;

            if a != b {
                differences.push(label.to_string());
            }
        }
        (None, None) => {}
        _ => {
            *missing_information = true;
        }
    }
}

/// Compara dos listas de características.
fn compare_vectors<T: PartialEq>(
    first: &[T],
    second: &[T],
    label: &str,
    differences: &mut Vec<String>,
    missing_information: &mut bool,
    compared_information: &mut bool,
) {
    match (first.is_empty(), second.is_empty()) {
        (false, false) => {
            *compared_information = true;

            if first != second {
                differences.push(label.to_string());
            }
        }
        (true, true) => {}
        _ => {
            *missing_information = true;
        }
    }
}
