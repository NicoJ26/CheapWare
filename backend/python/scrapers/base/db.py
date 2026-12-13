"""Guardado en PostgreSQL (Supabase)."""

import os
from dataclasses import dataclass

import psycopg

from .models import ScrapedItem
from .text import normalize_name


@dataclass
class SaveStats:
    new_listings: int = 0
    updated_listings: int = 0
    new_prices: int = 0
    unchanged_prices: int = 0


def connect() -> psycopg.Connection:
    url = os.environ.get("DATABASE_URL")
    if not url:
        raise RuntimeError("Falta DATABASE_URL (revisá tu archivo .env).")
    return psycopg.connect(url)


def ensure_store(conn: psycopg.Connection, slug: str, name: str, base_url: str) -> int:
    row = conn.execute(
        """
        insert into stores (slug, name, base_url)
        values (%s, %s, %s)
        on conflict (slug) do update
            set name = excluded.name, base_url = excluded.base_url
        returning id
        """,
        (slug, name, base_url),
    ).fetchone()
    return row[0]


def save_items(
    conn: psycopg.Connection, store_id: int, items: list[ScrapedItem]
) -> SaveStats:
    """Guarda publicaciones y precios. El precio solo se agrega si cambió
    respecto del último guardado, así el historial no se llena de repetidos."""
    stats = SaveStats()

    for item in items:
        listing_id, inserted = conn.execute(
            """
            insert into listings
                (store_id, url, original_name, normalized_name, in_stock, last_seen_at)
            values (%s, %s, %s, %s, %s, now())
            on conflict (store_id, url) do update
                set original_name   = excluded.original_name,
                    normalized_name = excluded.normalized_name,
                    in_stock        = excluded.in_stock,
                    last_seen_at    = now()
            returning id, (xmax = 0)
            """,
            (store_id, item.url, item.name, normalize_name(item.name), item.in_stock),
        ).fetchone()

        if inserted:
            stats.new_listings += 1
        else:
            stats.updated_listings += 1

        cursor = conn.execute(
            """
            insert into prices (listing_id, amount, currency)
            select %(l)s, %(a)s, %(c)s
            where not exists (
                select 1 from (
                    select amount, currency
                    from prices
                    where listing_id = %(l)s
                    order by scraped_at desc, id desc
                    limit 1
                ) last
                where last.amount = %(a)s and last.currency = %(c)s
            )
            """,
            {"l": listing_id, "a": item.price, "c": item.currency},
        )

        if cursor.rowcount:
            stats.new_prices += 1
        else:
            stats.unchanged_prices += 1

    return stats
