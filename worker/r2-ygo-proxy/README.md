# Proxy de caché bajo demanda en Cloudflare R2 para Yu-Gi-Oh!

YGOPRODeck prohíbe hacer *hotlinking* directo a `images.ygoprodeck.com`. Con este Worker **no necesitas descargar ni subir las 12,000+ imágenes**: la primera vez que aparece una carta en RandomDex V2, el Worker la guarda automáticamente en tu bucket gratuito de Cloudflare R2 y todas las visitas siguientes salen desde caché.

## Protecciones integradas (para blindar el \$0/mes)
1. **Caché de Edge (`caches.default`) delante de R2:** las imágenes repetidas se sirven desde el borde de Cloudflare (`X-Cache: HIT-EDGE`) sin consumir lecturas de R2.
2. **Validación estricta de tipo y tamaño:** solo acepta rutas `^/(cards|cards_cropped)/\d+\.jpg$`, verifica `Content-Type: image/*` y rechaza cualquier archivo mayor a **500 KB** (`512 KB`).
3. **Filtro de origen (`Origin` / `Referer`):** solo permite peticiones desde `fuku3d.tech`, `www.fuku3d.tech`, `rio77.github.io`, `localhost` y `127.0.0.1` (con CORS exacto + `Vary: Origin` para exportación PNG sin taint).

## Pasos (5 minutos, capa gratuita)

1. Crea una cuenta gratuita en [Cloudflare](https://dash.cloudflare.com/) y activa **R2** (10 GB gratis y tráfico de salida gratis).
2. En esta carpeta (`worker/r2-ygo-proxy`), inicia sesión y crea el bucket:
   ```bash
   npx wrangler login
   npx wrangler r2 bucket create randomdex-ygo-images
   ```
3. Despliega el Worker:
   ```bash
   npx wrangler deploy
   ```
4. Copia la URL que te devuelve Wrangler (por ejemplo `https://randomdex-ygo-proxy.<tu-subdominio>.workers.dev`).
5. Pégala en:
   - `public/config.json` → `"ygoImageBaseUrl": "https://randomdex-ygo-proxy.<tu-subdominio>.workers.dev"` (para todos los usuarios de tu web), **o**
   - El botón de **Ajustes (☁ R2)** dentro de la propia web para probarla al instante.
