"""Normalización de nombres.

Réplica en Python de normalize_name() de
backend/rust/crates/core/src/normalizer/text.rs.
La versión de Rust es la fuente de verdad: si cambia una, cambiar la otra.
"""

import re

_ACCENTS = str.maketrans("áéíóúüñ", "aeiouun")
_INCHES = re.compile(r"""(\d+(?:[.,]\d+)?)\s*(?:"|″|''|´´)""")


def normalize_name(name: str) -> str:
    normalized = name.lower().translate(_ACCENTS)
    normalized = _INCHES.sub(r"\1 pulgadas", normalized)
    return " ".join(normalized.split())
