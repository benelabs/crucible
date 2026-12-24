// Crucible PWA Service Worker
// Cache version is injected at build time via __VITE_CACHE_VERSION__ or falls
// back to a timestamp so each deploy gets a fresh cache automatically.
const CACHE_VERSION = self.__VITE_CACHE_VERSION__ || 'v-' + Date.now();
const CACHE_NAME = 'crucible-cache-' + CACHE_VERSION;

const STATIC_ASSETS = [
  '/',
  '/index.html',
  '/manifest.json',
  '/favicon.svg',
  '/icons.svg',
];

// Install — precache only known static assets
self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME).then((cache) => cache.addAll(STATIC_ASSETS))
      .then(() => self.skipWaiting())
  );
});

// Activate — delete every old cache so stale deploys are cleared automatically
self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys().then((names) =>
      Promise.all(names.filter((n) => n !== CACHE_NAME).map((n) => caches.delete(n)))
    ).then(() => self.clients.claim())
  );
});

function shouldBypass(request) {
  const url = new URL(request.url);
  // Bypass API calls, non-GET, non-same-origin, and authenticated requests
  if (request.method !== 'GET') return true;
  if (url.pathname.startsWith('/api/')) return true;
  if (url.origin !== self.location.origin) return true;
  if (request.headers.has('Authorization')) return true;
  // Only cache basic (same-origin) responses
  return false;
}

// Fetch — network-first for HTML navigation, cache-first for hashed static assets,
// bypass for API and authenticated requests
self.addEventListener('fetch', (event) => {
  if (shouldBypass(event.request)) return;

  const url = new URL(event.request.url);
  const isNavigation = event.request.mode === 'navigate';

  // Hashed assets (contain a hash in the filename) — cache-first
  const isHashedAsset = /\.[0-9a-f]{8,}\.(js|css|woff2?)$/.test(url.pathname);

  if (isHashedAsset) {
    event.respondWith(
      caches.match(event.request).then((cached) => {
        if (cached) return cached;
        return fetch(event.request).then((response) => {
          if (response.ok) {
            const clone = response.clone();
            caches.open(CACHE_NAME).then((cache) => cache.put(event.request, clone));
          }
          return response;
        });
      })
    );
    return;
  }

  // Navigation requests — network-first, fall back to cached /index.html
  if (isNavigation) {
    event.respondWith(
      fetch(event.request).catch(() => caches.match('/index.html'))
    );
    return;
  }

  // Everything else — network only (no caching of unknown resources)
});
