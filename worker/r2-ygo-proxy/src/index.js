const ALLOWED_KEY = /^\/(cards|cards_cropped)\/\d+\.jpg$/;
const ORIGIN_BASE = "https://images.ygoprodeck.com/images";
const MAX_IMAGE_BYTES = 512 * 1024; // 500 KB max guard

const ALLOWED_HOSTNAMES = new Set([
  "fuku3d.tech",
  "www.fuku3d.tech",
  "app.fuku3d.tech",
  "appassets.androidplatform.net",
  "rio77.github.io",
  "localhost",
  "127.0.0.1",
]);

function extractAllowedHost(rawUrl) {
  if (!rawUrl) return null;
  try {
    const parsed = new URL(rawUrl);
    return ALLOWED_HOSTNAMES.has(parsed.hostname.toLowerCase()) ? parsed : false;
  } catch {
    return false;
  }
}

function corsHeaders(allowOrigin, extra = {}) {
  return {
    "Access-Control-Allow-Origin": allowOrigin,
    "Access-Control-Allow-Methods": "GET, HEAD, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type",
    "Timing-Allow-Origin": allowOrigin,
    Vary: "Origin",
    ...extra,
  };
}

export default {
  async fetch(request, env, ctx) {
    // 1. Origin / Referer allowlist (blocks third-party hotlinking abuse)
    const originHeader = request.headers.get("Origin");
    const refererHeader = request.headers.get("Referer");

    let validatedOrigin = "*";
    if (originHeader) {
      const parsed = extractAllowedHost(originHeader);
      if (parsed === false) {
        return new Response("Forbidden origin", { status: 403 });
      }
      validatedOrigin = parsed.origin;
    } else if (refererHeader) {
      const parsed = extractAllowedHost(refererHeader);
      if (parsed === false) {
        return new Response("Forbidden referer", { status: 403 });
      }
      validatedOrigin = parsed.origin;
    }

    if (request.method === "OPTIONS") {
      return new Response(null, { status: 204, headers: corsHeaders(validatedOrigin) });
    }
    if (request.method !== "GET" && request.method !== "HEAD") {
      return new Response("Method Not Allowed", {
        status: 405,
        headers: corsHeaders(validatedOrigin),
      });
    }

    const url = new URL(request.url);
    if (!ALLOWED_KEY.test(url.pathname)) {
      return new Response("Not Found", {
        status: 404,
        headers: corsHeaders(validatedOrigin),
      });
    }

    const key = url.pathname.slice(1); // e.g. cards_cropped/46986414.jpg

    // 2. Cloudflare Edge Cache in front of R2 (minimizes R2 Class B read ops)
    const edgeCache = caches.default;
    const cacheKey = new Request(url.toString(), { method: "GET" });
    if (request.method === "GET") {
      const edgeHit = await edgeCache.match(cacheKey);
      if (edgeHit) {
        const headers = new Headers(edgeHit.headers);
        headers.set("Access-Control-Allow-Origin", validatedOrigin);
        headers.set("Timing-Allow-Origin", validatedOrigin);
        headers.set("Vary", "Origin");
        headers.set("X-Cache", "HIT-EDGE");
        return new Response(edgeHit.body, { status: edgeHit.status, headers });
      }
    }

    // 3. Check R2 persistent storage
    const cached = await env.YGO_IMAGES.get(key);
    if (cached) {
      const body = await cached.arrayBuffer();
      const baseHeaders = {
        "Content-Type": cached.httpMetadata?.contentType || "image/jpeg",
        "Cache-Control": "public, max-age=31536000, immutable",
      };

      if (request.method === "GET") {
        ctx.waitUntil(
          edgeCache.put(
            cacheKey,
            new Response(body, { status: 200, headers: corsHeaders("*", baseHeaders) })
          )
        );
      }

      return new Response(request.method === "HEAD" ? null : body, {
        status: 200,
        headers: corsHeaders(validatedOrigin, { ...baseHeaders, "X-Cache": "HIT-R2" }),
      });
    }

    // 4. Cache miss: fetch once from YGOPRODeck with strict MIME & size guard
    const upstream = await fetch(`${ORIGIN_BASE}/${key}`, {
      headers: {
        "User-Agent": "RandomDex-R2-Cache/2.0 (https://github.com/Rio77/RandomDex)",
      },
    });

    if (!upstream.ok) {
      return new Response("Upstream image not found", {
        status: upstream.status,
        headers: corsHeaders(validatedOrigin),
      });
    }

    const contentType = upstream.headers.get("Content-Type") || "";
    if (!contentType.toLowerCase().startsWith("image/")) {
      return new Response("Invalid upstream content type", {
        status: 502,
        headers: corsHeaders(validatedOrigin),
      });
    }

    const contentLengthHeader = Number(upstream.headers.get("Content-Length") || "0");
    if (contentLengthHeader > MAX_IMAGE_BYTES) {
      return new Response("Upstream image too large", {
        status: 502,
        headers: corsHeaders(validatedOrigin),
      });
    }

    const body = await upstream.arrayBuffer();
    if (body.byteLength === 0 || body.byteLength > MAX_IMAGE_BYTES) {
      return new Response("Upstream image size rejected", {
        status: 502,
        headers: corsHeaders(validatedOrigin),
      });
    }

    const baseHeaders = {
      "Content-Type": contentType,
      "Cache-Control": "public, max-age=31536000, immutable",
    };

    ctx.waitUntil(
      Promise.all([
        env.YGO_IMAGES.put(key, body, {
          httpMetadata: {
            contentType,
            cacheControl: "public, max-age=31536000, immutable",
          },
        }),
        edgeCache.put(
          cacheKey,
          new Response(body, { status: 200, headers: corsHeaders("*", baseHeaders) })
        ),
      ])
    );

    return new Response(request.method === "HEAD" ? null : body, {
      status: 200,
      headers: corsHeaders(validatedOrigin, { ...baseHeaders, "X-Cache": "MISS-STORED" }),
    });
  },
};
