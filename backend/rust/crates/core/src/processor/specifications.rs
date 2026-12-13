use crate::normalizer::ProductSpecifications;

/// Resultado de comparar las especificaciones de dos productos.
#[derive(Debug, PartialEq)]
pub enum SpecificationMatch {
    Compatible,
    Incompatible(Vec<String>),
    Indeterminate,
}

#[derive(Clone, Copy)]
enum SpecificationField {
    ScreenSize,
    Resolution,
    MemoryType,
    RamCapacities,
    StorageCapacities,
    StorageType,
    StorageFormFactor,
    OtherCapacities,
    Frequencies,
    StorageInterfaces,
    VideoMemory,
    PowerWatts,
    Socket,
    FormFactor,
    CoolingType,
    FanSizes,
    RadiatorSizes,
    FanCount,
    SupportedSockets,
}

const ALL_FIELDS: &[SpecificationField] = &[
    SpecificationField::ScreenSize,
    SpecificationField::Resolution,
    SpecificationField::MemoryType,
    SpecificationField::RamCapacities,
    SpecificationField::StorageCapacities,
    SpecificationField::StorageType,
    SpecificationField::StorageFormFactor,
    SpecificationField::OtherCapacities,
    SpecificationField::Frequencies,
    SpecificationField::StorageInterfaces,
    SpecificationField::VideoMemory,
    SpecificationField::PowerWatts,
    SpecificationField::Socket,
    SpecificationField::FormFactor,
    SpecificationField::CoolingType,
    SpecificationField::FanSizes,
    SpecificationField::RadiatorSizes,
    SpecificationField::FanCount,
    SpecificationField::SupportedSockets,
];

/// Mantiene la comparación general para compatibilidad con los tests existentes.
pub fn compare_specifications(
    first: &ProductSpecifications,
    second: &ProductSpecifications,
) -> SpecificationMatch {
    compare_selected_fields(first, second, ALL_FIELDS)
}

/// Compara únicamente las especificaciones relevantes para la categoría.

pub fn compare_specifications_for_category(
    first: &ProductSpecifications,
    second: &ProductSpecifications,
    category: Option<&str>,
) -> SpecificationMatch {
    use SpecificationField::*;

    match category {
        Some("procesador") => SpecificationMatch::Compatible,

        Some("monitor") => {
            compare_selected_fields(first, second, &[ScreenSize, Resolution, Frequencies])
        }

        Some("memoria ram") => {
            compare_selected_fields(first, second, &[MemoryType, RamCapacities, Frequencies])
        }

        Some("almacenamiento") => compare_selected_fields(
            first,
            second,
            &[
                StorageCapacities,
                StorageType,
                StorageInterfaces,
                StorageFormFactor,
            ],
        ),

        Some("placa de video") => compare_selected_fields(first, second, &[VideoMemory]),

        Some("fuente") => compare_selected_fields(first, second, &[PowerWatts]),

        Some("motherboard") => compare_selected_fields(first, second, &[Socket, FormFactor]),

        Some("refrigeracion") => compare_selected_fields(
            first,
            second,
            &[
                CoolingType,
                FanSizes,
                RadiatorSizes,
                FanCount,
                SupportedSockets,
            ],
        ),

        // Categorías no implementadas o sin detectar:
        // requieren revisión manual.
        _ => SpecificationMatch::Indeterminate,
    }
}

///MATCHING
fn compare_selected_fields(
    first: &ProductSpecifications,
    second: &ProductSpecifications,
    fields: &[SpecificationField],
) -> SpecificationMatch {
    let mut differences = Vec::new();
    let mut missing_information = false;
    let mut compared_information = false;

    for field in fields {
        match field {
            SpecificationField::ScreenSize => compare_optional(
                &first.screen_inches,
                &second.screen_inches,
                "Tamaño de pantalla",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::Resolution => compare_optional(
                &first.resolution,
                &second.resolution,
                "Resolución",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::MemoryType => compare_optional(
                &first.memory_type,
                &second.memory_type,
                "Generación de memoria RAM",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::RamCapacities => compare_vectors(
                &first.ram_capacities,
                &second.ram_capacities,
                "Capacidades de RAM",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::StorageCapacities => compare_vectors(
                &first.storage_capacities,
                &second.storage_capacities,
                "Capacidades de almacenamiento",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::StorageType => compare_optional(
                &first.storage_type,
                &second.storage_type,
                "Tipo de almacenamiento",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::StorageFormFactor => compare_optional(
                &first.storage_form_factor,
                &second.storage_form_factor,
                "Formato físico de almacenamiento",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::OtherCapacities => compare_vectors(
                &first.other_capacities,
                &second.other_capacities,
                "Otras capacidades",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::Frequencies => compare_vectors(
                &first.frequencies_hz,
                &second.frequencies_hz,
                "Frecuencias",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::StorageInterfaces => compare_vectors(
                &first.storage_interfaces,
                &second.storage_interfaces,
                "Interfaces de almacenamiento",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::VideoMemory => compare_vectors(
                &first.video_memory_capacities,
                &second.video_memory_capacities,
                "Memoria de video",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::PowerWatts => compare_optional(
                &first.power_watts,
                &second.power_watts,
                "Potencia",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::Socket => compare_optional(
                &first.socket,
                &second.socket,
                "Socket",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::FormFactor => compare_optional(
                &first.form_factor,
                &second.form_factor,
                "Formato de motherboard",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::CoolingType => compare_optional(
                &first.cooling_type,
                &second.cooling_type,
                "Tipo de refrigeracion",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::FanSizes => compare_vectors(
                &first.fan_sizes_mm,
                &second.fan_sizes_mm,
                "Tamanos de ventiladores",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::RadiatorSizes => compare_vectors(
                &first.radiator_sizes_mm,
                &second.radiator_sizes_mm,
                "Tamanos de radiador",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::FanCount => compare_optional(
                &first.fan_count,
                &second.fan_count,
                "Cantidad de ventiladores",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),

            SpecificationField::SupportedSockets => compare_vectors(
                &first.supported_sockets,
                &second.supported_sockets,
                "Sockets compatibles",
                &mut differences,
                &mut missing_information,
                &mut compared_information,
            ),
        }
    }

    if !differences.is_empty() {
        SpecificationMatch::Incompatible(differences)
    } else if missing_information || !compared_information {
        SpecificationMatch::Indeterminate
    } else {
        SpecificationMatch::Compatible
    }
}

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
