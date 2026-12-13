"""Estructuras compartidas por todos los scrapers."""

from dataclasses import dataclass
from decimal import Decimal


@dataclass(frozen=True)
class ScrapedItem:
    """Una publicación leída de una tienda."""

    external_id: str          # ID de la tienda (ej: ITEM=19847 en Maximus)
    url: str                  # URL canónica, sin parámetros de seguimiento
    name: str                 # nombre tal cual lo publica la tienda
    price: Decimal            # precio en moneda local
    currency: str = "ARS"
    in_stock: bool | None = None   # None = no se pudo determinar
