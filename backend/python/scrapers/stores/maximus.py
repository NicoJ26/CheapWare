"""Scraper de Maximus Gaming Hardware (maximus.com.ar).

Uso (desde backend/python):
    python -m scrapers.stores.maximus --category placas-de-video --dry-run
    python -m scrapers.stores.maximus --category placas-de-video
    python -m scrapers.stores.maximus --html-file pagina.html   # prueba sin red

El precio que se guarda es el de "Efectivo / Transferencia" (el que muestra
la tarjeta como precio principal), no el de cuotas.
"""

import argparse
import json
import re
from collections.abc import Callable, Iterator
from pathlib import Path
from urllib.parse import urlsplit, urlunsplit

from bs4 import BeautifulSoup
from dotenv import load_dotenv

from ..base import db
from ..base.http import PoliteClient
from ..base.models import ScrapedItem
from ..base.prices import parse_ar_price

STORE_SLUG = "maximus"
REPO_ROOT = Path(__file__).resolve().parents[4]
CONFIG_PATH = REPO_ROOT / "config" / "stores" / "stores.json"

_ITEM_ID = re.compile(r"ITEM=(\d+)")
_CATEGORY_ID = re.compile(r"(?<![A-Za-z])CAT=(\d+)")
_PAGE_NUMBER = re.compile(r"PAGE=(\d+)")


def _clean_url(href: str) -> str:
    """Quita parámetros (?PN=...) y fragmentos: la URL queda estable."""
    parts = urlsplit(href)
    return urlunsplit((parts.scheme, parts.netloc, parts.path, "", ""))


def _stock_from_button(card) -> bool | None:
    button = card.select_one(".mxCardProduct__ctaTxt")
    text = button.get_text(" ", strip=True).lower() if button else ""
    if "agregar" in text:
        return True
    if any(word in text for word in ("sin stock", "agotado", "avis")):
        return False
    return None  # no se pudo determinar


def parse_listing_page(html: str) -> list[ScrapedItem]:
    """Extrae los productos de una página de listado, sin repetidos."""
    soup = BeautifulSoup(html, "lxml")
    items: dict[str, ScrapedItem] = {}

    for card in soup.select("article.mxCardProduct"):
        link = card.select_one("a.mxCardProduct__link")
        if link is None or not link.get("href"):
            continue

        id_match = _ITEM_ID.search(link["href"])
        title = card.select_one(".mxCardProduct__title")
        price_tag = card.select_one(".mxCardProduct__price")
        price = parse_ar_price(price_tag.get_text(strip=True)) if price_tag else None

        if id_match is None or title is None or price is None:
            continue  # tarjeta incompleta: se omite

        external_id = id_match.group(1)
        if external_id in items:
            continue  # la portada repite productos en varios carruseles

        items[external_id] = ScrapedItem(
            external_id=external_id,
            url=_clean_url(link["href"]),
            name=title.get_text(" ", strip=True),
            price=price,
            in_stock=_stock_from_button(card),
        )

    return list(items.values())


def has_next_page(html: str, current: int, category_id: str) -> bool:
    """True si la página tiene un enlace de paginación a PAGE=current+1
    dentro de la misma categoría. Evita pedir páginas inexistentes, que
    podrían mostrar productos "sugeridos" de otras categorías."""
    soup = BeautifulSoup(html, "lxml")

    for link in soup.find_all("a", href=True):
        href = link["href"]
        category = _CATEGORY_ID.search(href)
        page = _PAGE_NUMBER.search(href)
        if (
            category
            and page
            and category.group(1) == category_id
            and int(page.group(1)) > current
        ):
            return True

    return False


def scrape_category(
    fetch: Callable[[str], str], url_template: str, max_pages: int = 50
) -> Iterator[list[ScrapedItem]]:
    """Recorre PAGE=1, 2, 3... siguiendo los enlaces de paginación.

    Corta cuando no hay enlace a la página siguiente, cuando una página no
    trae productos nuevos o al llegar a max_pages."""
    category = _CATEGORY_ID.search(url_template)
    if category is None:
        raise ValueError("La URL de la categoría debe incluir CAT=<número>")

    seen: set[str] = set()

    for page in range(1, max_pages + 1):
        html = fetch(url_template.format(page=page))
        fresh = [i for i in parse_listing_page(html) if i.external_id not in seen]

        if not fresh:
            return

        seen.update(item.external_id for item in fresh)
        yield fresh

        if not has_next_page(html, page, category.group(1)):
            return


def _report(items: list[ScrapedItem]) -> None:
    print(f"  {len(items)} productos")
    for item in items[:5]:
        stock = {True: "con stock", False: "sin stock", None: "stock ?"}[item.in_stock]
        print(f"    ${item.price:>12,.0f}  {item.name[:70]}  [{stock}]")
    if items:
        prices = [item.price for item in items]
        print(f"  mínimo ${min(prices):,.0f} | máximo ${max(prices):,.0f}")


def main() -> None:
    parser = argparse.ArgumentParser(description="Scraper de Maximus")
    parser.add_argument("--category", action="append", help="clave en stores.json")
    parser.add_argument("--max-pages", type=int, default=50)
    parser.add_argument("--dry-run", action="store_true", help="no guarda en la base")
    parser.add_argument("--html-file", help="analiza un HTML local (sin red ni base)")
    args = parser.parse_args()

    if args.html_file:
        html = Path(args.html_file).read_text(encoding="utf-8", errors="replace")
        items = parse_listing_page(html)
        print(f"{args.html_file}:")
        _report(items)
        if not items:
            raise SystemExit("No se encontró ningún producto: ¿cambió el HTML?")
        return

    load_dotenv(REPO_ROOT / ".env")
    config = json.loads(CONFIG_PATH.read_text(encoding="utf-8"))[STORE_SLUG]
    names = args.category or list(config["categories"])

    client = PoliteClient(
        config["base_url"], delay_range=tuple(config["delay_seconds"])
    )
    conn = None if args.dry_run else db.connect()

    try:
        store_id = (
            db.ensure_store(conn, STORE_SLUG, config["name"], config["base_url"])
            if conn
            else 0
        )

        for name in names:
            print(f"Categoría: {name}")
            total: list[ScrapedItem] = []

            for page_items in scrape_category(
                client.get_html, config["categories"][name], args.max_pages
            ):
                total.extend(page_items)
                if conn:
                    stats = db.save_items(conn, store_id, page_items)
                    conn.commit()
                    print(
                        f"  página: +{stats.new_listings} nuevos, "
                        f"{stats.new_prices} precios nuevos, "
                        f"{stats.unchanged_prices} sin cambios"
                    )

            _report(total)
            if not total:
                raise SystemExit(
                    f"'{name}': 0 productos. ¿Cambió el HTML o la URL de la categoría?"
                )
    finally:
        if conn:
            conn.close()


if __name__ == "__main__":
    main()
