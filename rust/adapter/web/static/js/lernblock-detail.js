// Offline-Knopf der Blockseite (lernblock_detail.html). Aus dem Inline-Skript der
// Django-Vorlage (CSP).
document.addEventListener('DOMContentLoaded', async () => {
    const knopf = document.getElementById('offline-laden');
    const hinweis = document.getElementById('offline-hinweis');
    const blockId = parseInt(knopf.dataset.id, 10);

    async function zeichne() {
        const vorhanden = await window.karteikartenDB.getLernblock(blockId);
        if (vorhanden) {
            const karten = await window.karteikartenDB.getKartenByLernblock(blockId);
            knopf.disabled = true;
            knopf.innerHTML = '<i class="bi bi-check-lg me-1"></i>Auf dem Gerät';
            hinweis.textContent = `${karten.length} Karten liegen lokal — im Offline-Modus lernbar, auch ohne Verbindung.`;
        } else if (navigator.onLine) {
            knopf.disabled = false;
            knopf.innerHTML = '<i class="bi bi-download me-1"></i>Für offline laden';
            hinweis.textContent = 'Holt diesen Lernblock auf das Gerät.';
        } else {
            knopf.disabled = true;
            hinweis.textContent = 'Zum Herunterladen brauchst du eine Verbindung.';
        }
    }

    knopf.addEventListener('click', async () => {
        knopf.disabled = true;
        knopf.innerHTML = '<span class="spinner-border spinner-border-sm me-1"></span>Lade...';
        try {
            const ergebnis = await window.karteikartenSync.downloadBloecke([blockId]);
            await zeichne();
            window.karteikartenSync.showStatus('online', `${ergebnis.karten} Karten sind jetzt offline verfügbar`);
        } catch (fehler) {
            console.error('Download fehlgeschlagen:', fehler);
            hinweis.textContent = 'Download fehlgeschlagen.';
            knopf.disabled = false;
            knopf.innerHTML = '<i class="bi bi-download me-1"></i>Für offline laden';
        }
    });

    window.addEventListener('online', zeichne);
    window.addEventListener('offline', zeichne);
    await zeichne();
});
