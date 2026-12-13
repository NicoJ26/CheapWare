"""Cliente HTTP 'educado': respeta robots.txt, espacia las consultas
y se identifica."""

import os
import random
import time
from urllib import robotparser
from urllib.parse import urlsplit

import requests

DEFAULT_USER_AGENT = (
    "CheapWareBot/0.1 (comparador de precios personal; "
    "contacto en el repositorio github.com/NicoJ26/CheapWare)"
)


class RobotsBlocked(Exception):
    """robots.txt no permite pedir esta URL (o no se pudo leer)."""


class PoliteClient:
    def __init__(
        self,
        base_url: str,
        delay_range: tuple[float, float] = (2.0, 4.0),
        retries: int = 3,
        timeout: float = 20.0,
    ):
        self.base_url = base_url.rstrip("/")
        self.delay_range = delay_range
        self.retries = retries
        self.timeout = timeout
        self.user_agent = os.environ.get("SCRAPER_USER_AGENT", DEFAULT_USER_AGENT)
        self.session = requests.Session()
        self.session.headers.update(
            {"User-Agent": self.user_agent, "Accept-Language": "es-AR,es;q=0.9"}
        )
        self._last_request = 0.0
        self._robots = self._load_robots()

    # -- robots.txt ---------------------------------------------------
    def _load_robots(self) -> robotparser.RobotFileParser:
        parser = robotparser.RobotFileParser()
        url = f"{self.base_url}/robots.txt"
        response = self.session.get(url, timeout=self.timeout)

        if response.status_code == 200:
            parser.parse(response.text.splitlines())
        elif response.status_code == 404:
            parser.parse([])  # sin robots.txt: no hay restricciones declaradas
        else:
            raise RobotsBlocked(
                f"No se pudo leer {url} (HTTP {response.status_code}); "
                "por precaución no se consulta el sitio."
            )
        return parser

    def allowed(self, url: str) -> bool:
        return self._robots.can_fetch(self.user_agent, url)

    # -- pedidos ------------------------------------------------------
    def _wait(self) -> None:
        pause = random.uniform(*self.delay_range)
        elapsed = time.monotonic() - self._last_request
        if elapsed < pause:
            time.sleep(pause - elapsed)

    def get_html(self, url: str) -> str:
        if urlsplit(url).netloc != urlsplit(self.base_url).netloc:
            raise ValueError(f"URL fuera de {self.base_url}: {url}")
        if not self.allowed(url):
            raise RobotsBlocked(f"robots.txt no permite pedir {url}")

        last_error: Exception | None = None
        for attempt in range(1, self.retries + 1):
            self._wait()
            try:
                response = self.session.get(url, timeout=self.timeout)
                self._last_request = time.monotonic()
            except requests.RequestException as error:
                last_error = error
            else:
                if response.status_code == 200:
                    return response.text
                if response.status_code in (429, 500, 502, 503, 504):
                    retry_after = response.headers.get("Retry-After", "")
                    extra = int(retry_after) if retry_after.isdigit() else 0
                    time.sleep(min(30, 5 * attempt + extra))
                    last_error = RuntimeError(f"HTTP {response.status_code}")
                else:
                    response.raise_for_status()

        raise RuntimeError(f"No se pudo obtener {url}: {last_error}")
