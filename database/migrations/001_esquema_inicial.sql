-- CheapWare - migración 001: esquema inicial
-- Pegar en el SQL Editor de Supabase (o aplicar con la CLI / sqlx).
-- Guardar en el repo como: database/migrations/001_esquema_inicial.sql

-- ---------------------------------------------------------------
-- Tiendas
-- ---------------------------------------------------------------
create table stores (
    id          bigint generated always as identity primary key,
    slug        text not null unique,          -- identificador corto, ej: 'compragamer'
    name        text not null,
    base_url    text not null,
    active      boolean not null default true, -- permite pausar una tienda sin borrarla
    created_at  timestamptz not null default now()
);

-- ---------------------------------------------------------------
-- Productos canónicos: "el mismo producto" entre tiendas
-- ---------------------------------------------------------------
create table products (
    id              bigint generated always as identity primary key,
    canonical_name  text not null,
    brand           text,
    category        text,
    created_at      timestamptz not null default now()
);

create index products_category_idx on products (category);
create index products_brand_idx    on products (brand);

-- ---------------------------------------------------------------
-- Publicaciones: lo que cada tienda vende (una fila por URL)
-- product_id es NULL hasta que el comparador la asocia a un producto.
-- ---------------------------------------------------------------
create table listings (
    id               bigint generated always as identity primary key,
    store_id         bigint not null references stores (id)   on delete cascade,
    product_id       bigint          references products (id) on delete set null,
    url              text   not null,
    original_name    text   not null,   -- tal cual lo publica la tienda
    normalized_name  text   not null,   -- salida de normalize_name()
    in_stock         boolean,
    last_seen_at     timestamptz,
    created_at       timestamptz not null default now(),
    unique (store_id, url)
);

create index listings_product_idx on listings (product_id);

-- ---------------------------------------------------------------
-- Historial de precios: nunca se pisa, siempre se agrega una fila
-- ---------------------------------------------------------------
create table prices (
    id          bigint generated always as identity primary key,
    listing_id  bigint not null references listings (id) on delete cascade,
    amount      numeric(12, 2) not null check (amount >= 0),
    currency    char(3) not null default 'ARS',
    scraped_at  timestamptz not null default now()
);

create index prices_listing_scraped_idx on prices (listing_id, scraped_at desc);

-- ---------------------------------------------------------------
-- Pares que el comparador marcó como "Review" para revisar a mano
-- ---------------------------------------------------------------
create table match_reviews (
    id            bigint generated always as identity primary key,
    listing_a_id  bigint not null references listings (id) on delete cascade,
    listing_b_id  bigint not null references listings (id) on delete cascade,
    similarity    smallint not null check (similarity between 0 and 100),
    reason        text,                                  -- ej: especificaciones faltantes
    status        text not null default 'pending'
                  check (status in ('pending', 'same', 'different')),
    created_at    timestamptz not null default now(),
    resolved_at   timestamptz,
    check (listing_a_id < listing_b_id),                 -- evita guardar (A,B) y (B,A)
    unique (listing_a_id, listing_b_id)
);

create index match_reviews_status_idx on match_reviews (status);

-- ---------------------------------------------------------------
-- Vistas de lectura
-- security_invoker = true: la vista respeta el RLS de quien consulta.
-- Sin esto, una vista saltea el RLS de las tablas y quedaría expuesta
-- por la API pública de Supabase.
-- ---------------------------------------------------------------
create view latest_prices
with (security_invoker = true) as
select distinct on (listing_id)
       listing_id, amount, currency, scraped_at
from prices
order by listing_id, scraped_at desc, id desc;

-- La publicación más barata de cada producto (solo con stock o sin dato).
-- Ojo: compara montos sin convertir; asume que todo está en la misma moneda.
create view cheapest_per_product
with (security_invoker = true) as
select distinct on (l.product_id)
       l.product_id,
       l.id        as listing_id,
       l.store_id,
       lp.amount,
       lp.currency,
       lp.scraped_at
from listings l
join latest_prices lp on lp.listing_id = l.id
where l.product_id is not null
  and coalesce(l.in_stock, true)
order by l.product_id, lp.amount asc;

-- ---------------------------------------------------------------
-- Seguridad: RLS activado y SIN políticas = cerrado para la API pública.
-- El backend se conecta con el usuario postgres (DATABASE_URL), que
-- no está sujeto a RLS, así que sigue funcionando.
-- ---------------------------------------------------------------
alter table stores         enable row level security;
alter table products       enable row level security;
alter table listings       enable row level security;
alter table prices         enable row level security;
alter table match_reviews  enable row level security;
