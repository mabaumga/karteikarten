// Eigener Name der Rust-Fassung (KK-35): Beim Wechsel von Django raeumt "activate" den alten
// Cache (karteikarten-v3) ab, statt Seiten der alten Fassung weiter auszuliefern.
const CACHE_NAME = 'karteikarten-rs-v1';

// Eigene Seiten, Skripte und Bootstrap (seit KK-35 unter /static/, nicht mehr von fremdem
// Server). Alles kommt vom eigenen Ursprung; ohne diese Dateien gibt es keinen Offline-Betrieb.
const EIGENE_ASSETS = [
    '/',
    '/lernen/offline/',
    '/js/db.js',
    '/js/sync.js',
    '/js/offline-learning.js',
    '/static/bootstrap/5.3.2/bootstrap.min.css',
    '/static/bootstrap/5.3.2/bootstrap.bundle.min.js',
    '/static/bootstrap-icons/1.11.1/bootstrap-icons.css',
    '/static/bootstrap-icons/1.11.1/fonts/bootstrap-icons.woff2',
    '/static/symbole/symbol-192.png'
];

// Install: Cache static assets
self.addEventListener('install', event => {
    event.waitUntil(
        caches.open(CACHE_NAME)
            .then(cache => cache.addAll(EIGENE_ASSETS))
            .then(() => self.skipWaiting())
    );
});

// Activate: Clean old caches
self.addEventListener('activate', event => {
    event.waitUntil(
        caches.keys().then(keys => {
            return Promise.all(
                keys.filter(key => key !== CACHE_NAME)
                    .map(key => caches.delete(key))
            );
        }).then(() => self.clients.claim())
    );
});

// Fetch: Network first, fallback to cache
self.addEventListener('fetch', event => {
    const url = new URL(event.request.url);

    // Skip non-GET requests
    if (event.request.method !== 'GET') return;

    // Skip API requests for sync (always network)
    if (url.pathname.startsWith('/api/sync/')) return;

    // For API karte/antwort - handle offline
    if (url.pathname.includes('/api/karte/') && url.pathname.includes('/antwort/')) {
        return; // Let the app handle offline via IndexedDB
    }

    // Handle page requests - Network first, fallback to cache
    if (event.request.mode === 'navigate') {
        event.respondWith(
            fetch(event.request)
                .then(response => {
                    // Cache successful page responses
                    if (response.ok) {
                        const clone = response.clone();
                        caches.open(CACHE_NAME).then(cache => {
                            cache.put(event.request, clone);
                        });
                    }
                    return response;
                })
                .catch(() => {
                    // Offline: Try cache, fallback to offline learning page
                    return caches.match(event.request)
                        .then(cached => {
                            if (cached) return cached;
                            // Redirect to offline learning page
                            return caches.match('/lernen/offline/') || caches.match('/');
                        });
                })
        );
        return;
    }

    // Handle static assets - Cache first, fallback to network. Alles unter /static/ zaehlt
    // dazu, nicht nur die vorab gecachten Dateien: bootstrap-icons.css laedt seine Schriften nach.
    const istStatisch = url.origin === self.location.origin && url.pathname.startsWith('/static/');
    if (istStatisch || EIGENE_ASSETS.includes(url.pathname)) {
        event.respondWith(
            caches.match(event.request)
                .then(cached => {
                    if (cached) return cached;
                    return fetch(event.request).then(response => {
                        if (response.ok) {
                            const clone = response.clone();
                            caches.open(CACHE_NAME).then(cache => {
                                cache.put(event.request, clone);
                            });
                        }
                        return response;
                    });
                })
        );
        return;
    }

    // Default: Network first, fallback to cache
    event.respondWith(
        fetch(event.request)
            .then(response => {
                if (response.ok && event.request.url.startsWith(self.location.origin)) {
                    const clone = response.clone();
                    caches.open(CACHE_NAME).then(cache => {
                        cache.put(event.request, clone);
                    });
                }
                return response;
            })
            .catch(() => {
                return caches.match(event.request)
                    .then(cached => cached || new Response('Offline', { status: 503 }));
            })
    );
});

// Background Sync: Sync queued answers when online
self.addEventListener('sync', event => {
    if (event.tag === 'sync-antworten') {
        event.waitUntil(syncQueuedAnswers());
    }
});

async function syncQueuedAnswers() {
    // This will be handled by the main app via karteikartenSync
    // Just notify all clients to sync
    const clients = await self.clients.matchAll();
    for (const client of clients) {
        client.postMessage({ type: 'SYNC_NEEDED' });
    }
}

// Listen for messages from main app
self.addEventListener('message', event => {
    if (event.data && event.data.type === 'SKIP_WAITING') {
        self.skipWaiting();
    }
});
