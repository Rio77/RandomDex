# RandomDex V2 — Creature Forge Studio

Reescritura completa de **RandomDex** en **Rust + WebAssembly (Leptos CSR + Trunk)**, alojada de forma estática en GitHub Pages (`fuku3d.tech`).

## 5 Universos integrados
1. **Pokémon** — PokéAPI GraphQL v1beta2 (nombres y habilidades en español, formas regionales/Mega/Gmax, stats base, shiny y cadena evolutiva).
2. **Digimon** — Digi-API (nivel, atributo, tipo, X-Antibody, fields y evoluciones previas/siguientes).
3. **Yu-Gi-Oh!** — YGOPRODeck API v7 (monstruos con arte recortado + carta completa, frame, ATK/DEF, arquetipo) + proxy de caché bajo demanda en Cloudflare R2.
4. **Medabots (Medarot)** — Medabots Fandom MediaWiki API (código de serie, cabeza, brazos, piernas y botón de 1 clic para enviar las 4 piezas al Blueprint Mecha).
5. **Monster Hunter** — `CrimsonNynja/monster-hunter-DB` + renders de Monster Hunter Wiki (especie, peligro, elementos, estados, debilidades, juegos e iconos de gremio).

## Arquitectura del Cargo Workspace
```text
crates/
├── core/        # Modelo unificado, RNG justo con seed, filtros, búsqueda fuzzy, Blueprints y URL encode
├── sync-cli/    # CLI en Rust que actualiza public/data/*.json (usado por GitHub Actions)
└── web/         # Frontend Leptos 0.7 (CSR) compilado a WebAssembly
public/
├── data/        # Catálogos JSON estáticos + manifest.json
├── Img/         # Logos e iconos
├── CNAME        # fuku3d.tech
└── config.json  # URL opcional de tu Cloudflare R2 Worker para Yu-Gi-Oh!
worker/
└── r2-ygo-proxy/ # Cloudflare Worker de caché bajo demanda para imágenes de Yu-Gi-Oh!
```

## Desarrollo local
```bash
# 1. Ejecutar tests unitarios del núcleo
cargo test --workspace

# 2. Actualizar los 5 catálogos locales (requiere internet)
cargo run --release -p randomdex-sync -- --out public/data

# 3. Levantar servidor local con recarga en vivo
trunk serve --open

# 4. Compilar bundle estático de producción
trunk build --release
```

## Imágenes de Yu-Gi-Oh! sin hotlinking (Cloudflare R2)
Sigue la guía de 5 minutos en [worker/r2-ygo-proxy/README.md](worker/r2-ygo-proxy/README.md) para desplegar el Worker gratuito de caché bajo demanda sin tener que descargar ni subir las 12,000+ imágenes manualmente.
