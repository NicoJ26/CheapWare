# CheapWare

Comparador de precios que consulta tiendas online de nuestro país, guarda los precios en una base de datos y recomienda la opción más barata de cada producto.

> **Estado:** en desarrollo temprano. Por ahora solo existe la estructura del proyecto; todavía no hay scrapers, esquema de base de datos ni interfaz.

## Cómo funciona

1. Los **scrapers** (Python) visitan las páginas de producto de cada tienda y extraen nombre, precio y enlace.
2. El **normalizador** (Rust) identifica qué publicaciones de distintas tiendas son el mismo producto.
3. Los precios se guardan en **PostgreSQL** (Supabase) junto con la fecha, para conservar el historial.
4. La **API** (Rust) responde las consultas del frontend sin pedirle nada a las tiendas en tiempo real.
5. El **frontend** (Next.js) muestra los resultados y resalta el precio más bajo.

Los precios se actualizan cada cierto tiempo (se evalúa cada 3 días como punto de partida), no en cada búsqueda.

## Tecnologías

| Componente      | Tecnología                  |
|-----------------|-----------------------------|
| Frontend        | Next.js + TypeScript        |
| API y motor     | Rust                        |
| Scraping        | Python (+ Playwright)       |
| Base de datos   | PostgreSQL (Supabase)       |
| Hosting         | Railway                     |
| Repositorio     | GitHub                      |

## Estructura del repositorio

```
CheapWare/
├── backend/
│   ├── rust/
│   │   ├── Cargo.toml              # workspace
│   │   └── crates/
│   │       ├── api/                # servidor para el frontend
│   │       └── core/
│   │           └── src/
│   │               ├── normalizer/ # identificar productos equivalentes
│   │               ├── processor/  # procesar y comparar precios
│   │               └── scheduler/  # coordinar actualizaciones
│   └── python/
│       ├── scrapers/
│       │   ├── base/               # lógica común de los scrapers
│       │   └── stores/             # un scraper por tienda
│       ├── extractors/
│       └── requirements.txt
├── frontend/
│   └── nextjs/
├── config/
│   └── stores/                     # configuración de las tiendas
├── database/
│   └── migrations/                 # esquema SQL
├── docs/
├── .env.example
├── .gitignore
└── README.md
```

## Responsabilidades

| Parte        | Qué hace                                      |
|--------------|-----------------------------------------------|
| `api`        | Comunicación con el frontend                  |
| `core`       | Lógica central del sistema                    |
| `normalizer` | Identificar productos equivalentes            |
| `processor`  | Procesar y comparar precios                   |
| `scheduler`  | Coordinar las actualizaciones                 |
| `scrapers`   | Extraer información de las tiendas            |
| `database`   | Guardar productos y precios                   |

## Requisitos

- [Rust](https://rustup.rs/) (la edición 2024 requiere Rust 1.85 o superior)
- Python 3.11 o superior
- Node.js (cuando empiece el frontend)
- Git

## Cómo empezar

```bash
git clone https://github.com/NicoJ26/CheapWare.git
cd CheapWare
```

Probar el workspace de Rust:

```bash
cd backend/rust
cargo test --workspace
```

Las variables de entorno van en un archivo `.env` (nunca se sube al repositorio). Usá `.env.example` como plantilla.

## Cómo colaborar

- No trabajar directo en `main`: crear una rama por tarea y abrir un pull request.
- Antes de empezar, `git pull` en `main` para tener la estructura al día.
- No subir `target/`, `node_modules/`, claves ni archivos `.env`.

## Scraping responsable

- Revisar el `robots.txt` y los términos de uso de cada tienda antes de agregarla.
- Espaciar las consultas para no saturar los sitios.
- Preferir una API oficial o un feed de afiliados cuando la tienda lo ofrezca.

## Próximos pasos

- [ ] Esquema SQL inicial (tiendas, productos, precios con historial)
- [ ] Primer scraper de una tienda
- [ ] Segunda y tercera tienda
- [ ] Normalizador de productos
- [ ] API con búsqueda y detalle de producto
- [ ] Interfaz en Next.js
- [ ] Actualización automática y despliegue en Railway
