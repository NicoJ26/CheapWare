from decimal import Decimal

from scrapers.base.prices import parse_ar_price
from scrapers.base.text import normalize_name
from scrapers.stores.maximus import parse_listing_page, scrape_category


def card(item_id, name, price, button="Agregar al carrito"):
    return f"""
    <article class="mxCardProduct" id="card-{item_id}">
      <a class="mxCardProduct__link"
         href="https://www.maximus.com.ar/Producto/x/ITEM={item_id}/maximus.aspx?PN=ABC-{item_id}">
        <div class="mxCardProduct__body">
          <h3 class="mxCardProduct__title"> {name} </h3>
          <div class="mxCardProduct__prices">
            <div class="mxCardProduct__oldPrice">$999.999</div>
            <div class="mxCardProduct__price">{price}</div>
          </div>
          <button class="mxCardProduct__cta"><span class="mxCardProduct__ctaTxt">{button}</span></button>
        </div>
      </a>
    </article>"""


# ---- precios --------------------------------------------------------
def test_miles_con_punto():
    assert parse_ar_price("$104.076") == Decimal("104076")
    assert parse_ar_price("$1.008.015") == Decimal("1008015")
    assert parse_ar_price("$9.600") == Decimal("9600")
    assert parse_ar_price("$ 566.400 ") == Decimal("566400")


def test_decimales_con_coma():
    assert parse_ar_price("$1.234,50") == Decimal("1234.50")
    assert parse_ar_price("99,90") == Decimal("99.90")


def test_precios_invalidos():
    assert parse_ar_price("") is None
    assert parse_ar_price(None) is None
    assert parse_ar_price("Consultar") is None
    assert parse_ar_price("$0") is None
    assert parse_ar_price("12.5") is None  # ambiguo: no se adivina


# ---- nombres --------------------------------------------------------
def test_normalize_name_igual_que_rust():
    assert normalize_name("MONITOR  Samsung 27\" Muñeca") == "monitor samsung 27 pulgadas muneca"
    assert normalize_name("Notebook 15,6″ IPS") == "notebook 15,6 pulgadas ips"


# ---- parser ---------------------------------------------------------
def test_parsea_tarjetas():
    html = card(1, "Placa de Video MSI RTX 4060 8GB", "$1.250.000") + card(
        2, "Mouse Logitech", "$30.938", button="Sin stock"
    )
    items = parse_listing_page(html)

    assert [i.external_id for i in items] == ["1", "2"]
    assert items[0].price == Decimal("1250000")        # no toma el oldPrice
    assert items[0].name == "Placa de Video MSI RTX 4060 8GB"
    assert items[0].url.endswith("/ITEM=1/maximus.aspx")  # sin ?PN=
    assert items[0].in_stock is True
    assert items[1].in_stock is False


def test_ignora_repetidos_y_tarjetas_incompletas():
    html = card(1, "A", "$100") + card(1, "A", "$100") + card(3, "Sin precio", "Consultar")
    assert [i.external_id for i in parse_listing_page(html)] == ["1"]


def test_html_sin_tarjetas():
    assert parse_listing_page("<html><body>nada</body></html>") == []


# ---- paginación -----------------------------------------------------
TEMPLATE = "http://x/Productos/c/maximus.aspx?/CAT=10/SCAT=-1/M=-1/OR=1/PAGE={page}/"


def pager(*numbers, cat=10):
    links = "".join(
        f'<a href="http://x/Productos/c/maximus.aspx?/CAT={cat}/SCAT=-1/M=-1/OR=1/PAGE={n}/">{n}</a>'
        for n in numbers
    )
    return f"<ul>{links}</ul>"


def make_fetch(pages, pedidas):
    def fetch(url):
        n = int(url.split("PAGE=")[1].rstrip("/"))
        pedidas.append(n)
        return pages[n]

    return fetch


def test_sigue_los_enlaces_de_paginacion():
    pages = {
        1: card(1, "A", "$10") + card(2, "B", "$20") + pager(1, 2, 3),
        2: card(3, "C", "$30") + pager(1, 2, 3),
        3: card(4, "D", "$40") + pager(1, 2, 3),
    }
    pedidas = []

    result = list(scrape_category(make_fetch(pages, pedidas), TEMPLATE))

    assert [[i.external_id for i in p] for p in result] == [["1", "2"], ["3"], ["4"]]
    assert pedidas == [1, 2, 3]   # no pide la página 4


def test_categoria_de_una_sola_pagina():
    pedidas = []
    pages = {1: card(1, "A", "$10")}   # sin paginación

    result = list(scrape_category(make_fetch(pages, pedidas), TEMPLATE))

    assert len(result) == 1
    assert pedidas == [1]


def test_ignora_enlaces_de_otras_categorias():
    pages = {1: card(1, "A", "$10") + pager(1, 2, cat=99)}  # otra categoría
    pedidas = []

    list(scrape_category(make_fetch(pages, pedidas), TEMPLATE))

    assert pedidas == [1]


def test_corta_si_la_pagina_no_trae_nuevos():
    pages = {
        1: card(1, "A", "$10") + pager(1, 2, 3),
        2: card(1, "A", "$10") + pager(1, 2, 3),   # repite la anterior
    }
    pedidas = []

    result = list(scrape_category(make_fetch(pages, pedidas), TEMPLATE))

    assert len(result) == 1
    assert pedidas == [1, 2]


def test_respeta_max_pages():
    pages = {n: card(n, f"P{n}", "$10") + pager(1, 2, 3, 4, 5, 6) for n in range(1, 7)}
    pedidas = []

    result = list(scrape_category(make_fetch(pages, pedidas), TEMPLATE, max_pages=3))

    assert len(result) == 3


def test_template_sin_categoria_falla():
    import pytest

    with pytest.raises(ValueError):
        list(scrape_category(lambda url: "", "http://x/?PAGE={page}"))
