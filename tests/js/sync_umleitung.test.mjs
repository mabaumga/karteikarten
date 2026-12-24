// KK-38: Eine Umleitung zur Anmeldeseite ist kein erfolgreiches Hochladen.
//
// Ohne gueltige Sitzung antwortet /api/sync/push/ mit 302 auf /login/; fetch folgt
// der Umleitung und liefert 200 mit der Anmeldeseite (response.ok, redirected).
// Die Offline-Antwort darf dann nicht aus der Warteschlange verschwinden.
//
// Laeuft mit `node --test` (ueber tests/test_sync_js.py im Gate).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

const SYNC_JS = fileURLToPath(new URL(
    '../../src/karteikarten/templates/karteikarten/js/sync.js', import.meta.url));

function antwort({ status = 200, redirected = false, url = '', contentType = 'application/json' } = {}) {
    return {
        ok: status >= 200 && status < 300,
        status,
        redirected,
        url,
        headers: { get: (name) => (name.toLowerCase() === 'content-type' ? contentType : null) },
        json: async () => ({ success: true }),
    };
}

const ANMELDESEITE = antwort({
    status: 200, redirected: true, url: 'https://karten.example/login/?next=/api/sync/push/',
    contentType: 'text/html; charset=utf-8',
});

function ladeSync(fetchAntwort) {
    const warteschlange = [{ id: 1, type: 'antwort', karte_id: 7, richtig: true, modus: 'klassisch' }];
    const gesendet = [];
    const db = {
        getSyncQueue: async () => [...warteschlange],
        removeSyncItem: async (id) => {
            const i = warteschlange.findIndex((e) => e.id === id);
            if (i >= 0) warteschlange.splice(i, 1);
        },
        addToSyncQueue: async (e) => { warteschlange.push({ id: warteschlange.length + 100, ...e }); },
        updateKarteStatus: async () => ({ fach: 2 }),
    };
    const window = { addEventListener() {}, karteikartenDB: db };
    const kontext = {
        window,
        navigator: { onLine: true },
        document: { cookie: 'csrftoken=abc', getElementById: () => null, createElement: () => ({ style: {} }), body: { appendChild() {} } },
        console: { log() {}, error() {} },
        setTimeout() {},
        fetch: async (url, opts) => { gesendet.push({ url, opts }); return fetchAntwort; },
    };
    vm.createContext(kontext);
    vm.runInContext(readFileSync(SYNC_JS, 'utf8'), kontext);
    return { sync: window.karteikartenSync, warteschlange, gesendet };
}

test('Umleitung zur Anmeldeseite beim Hochladen behaelt die Offline-Antwort', async () => {
    const { sync, warteschlange, gesendet } = ladeSync(ANMELDESEITE);
    await sync.pushToServer();
    assert.equal(gesendet.length, 1);
    assert.equal(warteschlange.length, 1, 'Offline-Antwort wurde trotz Umleitung geloescht');
});

test('Erfolgreiches Hochladen entfernt die Offline-Antwort', async () => {
    const { sync, warteschlange } = ladeSync(antwort());
    await sync.pushToServer();
    assert.equal(warteschlange.length, 0);
});

test('Fehlerstatus beim Hochladen behaelt die Offline-Antwort', async () => {
    const { sync, warteschlange } = ladeSync(antwort({ status: 400 }));
    await sync.pushToServer();
    assert.equal(warteschlange.length, 1);
});

test('Umleitung zur Anmeldeseite beim direkten Senden legt die Antwort in die Warteschlange', async () => {
    const { sync, warteschlange } = ladeSync(ANMELDESEITE);
    warteschlange.length = 0;
    await sync.saveAntwort(7, true, 'klassisch');
    assert.equal(warteschlange.length, 1, 'Antwort ging ohne Sitzung verloren');
});

test('Erfolgreiches direktes Senden legt nichts in die Warteschlange', async () => {
    const { sync, warteschlange } = ladeSync(antwort());
    warteschlange.length = 0;
    await sync.saveAntwort(7, true, 'klassisch');
    assert.equal(warteschlange.length, 0);
});
