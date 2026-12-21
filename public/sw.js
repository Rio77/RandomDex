const APP_CACHE = 'randomdex-app-v240';
const IMG_CACHE = 'randomdex-img-cache-v1';
const PREF_CACHE = 'randomdex-sw-prefs';
const PREF_IMG_KEY = '/__rdx_img_cache_enabled';
const MAX_IMG_ENTRIES = 2500;

const IMG_HOSTS = new Set([
  'raw.githubusercontent.com',
  'wikimon.net',
  'randomdex-ygo-proxy.r2-ygo-proxy.workers.dev',
  'static.wikia.nocookie.net',
  'images.ygoprodeck.com',
]);

self.addEventListener('install', () => {
  self.skipWaiting();
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(
        keys
          .filter((k) => k.startsWith('randomdex-app-') && k !== APP_CACHE)
          .map((k) => caches.delete(k))
      );
      await self.clients.claim();
    })()
  );
});

async function isImageCacheEnabled() {
  try {
    const cache = await caches.open(PREF_CACHE);
    const resp = await cache.match(PREF_IMG_KEY);
    if (!resp) return false;
    return (await resp.text()) === '1';
  } catch {
    return false;
  }
}

async function setImageCacheEnabled(enabled) {
  const cache = await caches.open(PREF_CACHE);
  await cache.put(
    PREF_IMG_KEY,
    new Response(enabled ? '1' : '0', {
      headers: { 'Content-Type': 'text/plain' },
    })
  );
}

async function trimImageCacheIfNeeded(cache) {
  const keys = await cache.keys();
  if (keys.length <= MAX_IMG_ENTRIES) return;
  const excess = keys.length - MAX_IMG_ENTRIES;
  for (let i = 0; i < excess; i++) {
    await cache.delete(keys[i]);
  }
}

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;

  let url;
  try {
    url = new URL(req.url);
  } catch {
    return;
  }

  // Same-origin app shell & catalogs (PWA offline support)
  if (url.origin === self.location.origin) {
    const isDynamic =
      req.mode === 'navigate' ||
      url.pathname.endsWith('.html') ||
      url.pathname.includes('/data/') ||
      url.pathname.endsWith('config.json') ||
      url.pathname.endsWith('version.json') ||
      url.pathname.endsWith('manifest.webmanifest');

    event.respondWith(
      (async () => {
        const cache = await caches.open(APP_CACHE);
        if (isDynamic) {
          try {
            const fresh = await fetch(req);
            if (fresh && fresh.ok) {
              cache.put(req, fresh.clone());
            }
            return fresh;
          } catch {
            const cached = await cache.match(req);
            if (cached) return cached;
            if (req.mode === 'navigate') {
              const fallback = await cache.match('./index.html');
              if (fallback) return fallback;
            }
            return new Response('Offline', { status: 503 });
          }
        }

        const cached = await cache.match(req);
        if (cached) return cached;
        try {
          const fresh = await fetch(req);
          if (fresh && fresh.ok) {
            cache.put(req, fresh.clone());
          }
          return fresh;
        } catch {
          return new Response('', { status: 503 });
        }
      })()
    );
    return;
  }

  // External artwork (only cached when user explicitly enables offline image cache)
  if (IMG_HOSTS.has(url.hostname)) {
    event.respondWith(
      (async () => {
        const enabled = await isImageCacheEnabled();
        if (!enabled) {
          return fetch(req);
        }
        const cache = await caches.open(IMG_CACHE);
        const cached = await cache.match(req);
        if (cached) return cached;
        try {
          const fresh = await fetch(req);
          if (fresh && (fresh.ok || fresh.type === 'opaque')) {
            await cache.put(req, fresh.clone());
            trimImageCacheIfNeeded(cache).catch(() => {});
          }
          return fresh;
        } catch {
          return new Response('', { status: 504 });
        }
      })()
    );
  }
});

self.addEventListener('message', (event) => {
  const data = event.data || {};
  const port = event.ports && event.ports[0];

  if (data.type === 'SET_IMAGE_CACHE') {
    event.waitUntil(
      (async () => {
        await setImageCacheEnabled(Boolean(data.enabled));
        if (port) port.postMessage({ ok: true });
      })()
    );
    return;
  }

  if (data.type === 'GET_IMAGE_CACHE_STATS') {
    event.waitUntil(
      (async () => {
        try {
          const cache = await caches.open(IMG_CACHE);
          const keys = await cache.keys();
          let bytes = 0;
          for (const k of keys) {
            const resp = await cache.match(k);
            if (!resp) continue;
            if (resp.type === 'opaque') {
              bytes += 35840; // ~35 KB estimate for opaque cross-origin art
            } else {
              const lenHdr = resp.headers.get('content-length');
              if (lenHdr && Number(lenHdr) > 0) {
                bytes += Number(lenHdr);
              } else {
                const blob = await resp.clone().blob();
                bytes += blob.size;
              }
            }
          }
          if (port) port.postMessage({ count: keys.length, bytes });
        } catch {
          if (port) port.postMessage({ count: 0, bytes: 0 });
        }
      })()
    );
    return;
  }

  if (data.type === 'CLEAR_IMAGE_CACHE') {
    event.waitUntil(
      (async () => {
        await caches.delete(IMG_CACHE);
        if (port) port.postMessage({ count: 0, bytes: 0 });
      })()
    );
  }
});
