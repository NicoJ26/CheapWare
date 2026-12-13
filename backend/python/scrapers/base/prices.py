"""Lectura de precios en formato argentino."""

import re
from decimal import Decimal, InvalidOperation

_NUMBER = re.compile(r"\$?\s*([\d.,]+)")
_THOUSANDS = re.compile(r"\d{1,3}(\.\d{3})+")


def parse_ar_price(text: str | None) -> Decimal | None:
    """Convierte '$1.008.015' en Decimal('1008015').

    En Argentina el punto separa miles y la coma los decimales, así que
    '$104.076' son ciento cuatro mil pesos, no ciento cuatro con 076.
    Devuelve None si el texto no se puede interpretar sin ambigüedad.
    """
    match = _NUMBER.search(text or "")
    if not match:
        return None

    raw = match.group(1).strip(".,")

    if "," in raw:
        raw = raw.replace(".", "").replace(",", ".")
    elif "." in raw:
        if not _THOUSANDS.fullmatch(raw):
            return None  # ambiguo (ej: '12.5'): mejor fallar que adivinar
        raw = raw.replace(".", "")

    try:
        value = Decimal(raw)
    except InvalidOperation:
        return None

    return value if value > 0 else None
