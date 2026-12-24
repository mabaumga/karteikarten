// Seite „Offline lernen“ (lernen_offline.html). Aus dem Inline-Skript der Django-Vorlage. Statt
// confirm() fragt der Dialog #bestaetigung aus basis.html, statt alert() steht ein Hinweis im
// Text (CSP, kein Dialog). Die Liste der Blöcke steht als JSON in #verfuegbare-bloecke.
document.addEventListener('DOMContentLoaded', async () => {
    const blockList = document.getElementById('block-list');
    const downloadList = document.getElementById('download-list');
    const startBtn = document.getElementById('start-learning');
    const blockSelection = document.getElementById('block-selection');
    const learningContainer = document.getElementById('offline-learning-container');
    const statusBadge = document.querySelector('#connection-status .badge');
    const statusText = document.getElementById('status-text');
    const syncHinweis = document.getElementById('sync-hinweis');

    // Die Liste kommt serverseitig mit; offline ist es die zuletzt gesehene Fassung.
    const verfuegbar = JSON.parse(document.getElementById('verfuegbare-bloecke').textContent);

    function escapeHtml(text) {
        const div = document.createElement('div');
        div.textContent = text;
        return div.innerHTML;
    }

    // Rückfrage im Dialog der Seite; ohne Bootstrap wird ohne Rückfrage entfernt.
    function bestaetigen(text) {
        return new Promise((fertig) => {
            const dialog = document.getElementById('bestaetigung');
            if (!dialog || !window.bootstrap) { fertig(true); return; }
            dialog.querySelector('.modal-body').textContent = text;
            const modal = window.bootstrap.Modal.getOrCreateInstance(dialog);
            const ok = dialog.querySelector('[data-bestaetigung-ok]');
            let ergebnis = false;
            const klick = () => { ergebnis = true; modal.hide(); };
            ok.addEventListener('click', klick);
            dialog.addEventListener('hidden.bs.modal', () => {
                ok.removeEventListener('click', klick);
                fertig(ergebnis);
            }, { once: true });
            modal.show();
        });
    }

    function updateConnectionStatus() {
        if (navigator.onLine) {
            statusBadge.className = 'badge bg-success';
            statusText.textContent = 'Online';
        } else {
            statusBadge.className = 'badge bg-warning';
            statusText.textContent = 'Offline';
        }
        zeichneDownloadListe();
    }

    window.addEventListener('online', updateConnectionStatus);
    window.addEventListener('offline', updateConnectionStatus);

    let geladeneIds = [];

    // === Auf dem Gerät ===

    async function loadBlocks() {
        try {
            const blocks = await window.karteikartenDB.getLernbloecke();
            geladeneIds = blocks.map(b => b.id);

            if (blocks.length === 0) {
                blockList.innerHTML = `
                    <div class="alert alert-info mb-0">
                        <i class="bi bi-info-circle me-2"></i>
                        Noch nichts auf dem Gerät. Lade unten einen Lernblock herunter.
                    </div>
                `;
                updateStartButton();
                return;
            }

            let html = '';
            for (const block of blocks) {
                const karten = await window.karteikartenDB.getKartenByLernblock(block.id);
                const faellige = await window.karteikartenDB.getFaelligeKarten([block.id]);

                html += `
                    <div class="d-flex align-items-center gap-2 mb-2">
                        <div class="form-check flex-grow-1 mb-0">
                            <input class="form-check-input block-checkbox" type="checkbox"
                                   value="${block.id}" id="block-${block.id}"
                                   data-faellig="${faellige.length}">
                            <label class="form-check-label d-flex justify-content-between w-100" for="block-${block.id}">
                                <span>${escapeHtml(block.name)}
                                    <span class="text-muted small">· ${karten.length} Karten</span>
                                </span>
                                <span class="badge ${faellige.length > 0 ? 'bg-primary' : 'bg-secondary'}">
                                    ${faellige.length} fällig
                                </span>
                            </label>
                        </div>
                        <button type="button" class="btn btn-sm btn-outline-danger block-entfernen"
                                data-id="${block.id}" data-name="${escapeHtml(block.name)}"
                                title="Vom Gerät entfernen">
                            <i class="bi bi-trash"></i>
                        </button>
                    </div>
                `;
            }

            blockList.innerHTML = html;

            document.querySelectorAll('.block-checkbox').forEach(cb => {
                cb.addEventListener('change', updateStartButton);
            });
            document.querySelectorAll('.block-entfernen').forEach(btn => {
                btn.addEventListener('click', () => entferneBlock(btn));
            });
            updateStartButton();

        } catch (error) {
            console.error('Fehler beim Laden der Blöcke:', error);
            blockList.innerHTML = `
                <div class="alert alert-danger mb-0">
                    <i class="bi bi-exclamation-triangle me-2"></i>
                    Fehler beim Laden der Daten.
                </div>
            `;
        }
    }

    async function entferneBlock(btn) {
        const id = parseInt(btn.dataset.id, 10);
        if (!await bestaetigen(`"${btn.dataset.name}" vom Gerät entfernen? Der Lernstand auf dem Server bleibt erhalten.`)) {
            return;
        }
        btn.disabled = true;
        await window.karteikartenSync.entferneBlock(id);
        await loadBlocks();
        zeichneDownloadListe();
    }

    function updateStartButton() {
        const checked = document.querySelectorAll('.block-checkbox:checked');
        let totalFaellig = 0;
        checked.forEach(cb => {
            totalFaellig += parseInt(cb.dataset.faellig, 10) || 0;
        });

        startBtn.disabled = checked.length === 0 || totalFaellig === 0;

        if (totalFaellig > 0) {
            startBtn.innerHTML = `<i class="bi bi-play-fill me-2"></i>${totalFaellig} Karten lernen`;
        } else {
            startBtn.innerHTML = `<i class="bi bi-play-fill me-2"></i>Lernen starten`;
        }
    }

    // === Herunterladen ===

    function zeichneDownloadListe() {
        const offen = verfuegbar.filter(b => !geladeneIds.includes(b.id));

        if (verfuegbar.length === 0) {
            downloadList.innerHTML = `
                <div class="alert alert-info mb-0">
                    <i class="bi bi-info-circle me-2"></i>
                    Du hast noch keine Lernblöcke ausgewählt.
                    <a href="/meine-lernbloecke/" class="alert-link">Jetzt auswählen</a>
                </div>
            `;
            return;
        }

        if (offen.length === 0) {
            downloadList.innerHTML = `
                <p class="text-success small mb-0">
                    <i class="bi bi-check-circle me-1"></i>
                    Alle deine Lernblöcke liegen auf dem Gerät.
                </p>
            `;
            return;
        }

        const gesperrt = !navigator.onLine;
        let html = '';
        for (const block of offen) {
            html += `
                <div class="d-flex justify-content-between align-items-center mb-2">
                    <span>${escapeHtml(block.name)}
                        <span class="text-muted small">· ${block.karten_anzahl} Karten</span>
                    </span>
                    <button type="button" class="btn btn-sm btn-outline-primary block-laden"
                            data-id="${block.id}" ${gesperrt ? 'disabled' : ''}>
                        <i class="bi bi-download me-1"></i>Laden
                    </button>
                </div>
            `;
        }
        if (gesperrt) {
            html += `<p class="text-muted small mb-0 mt-2">
                <i class="bi bi-wifi-off me-1"></i>Zum Herunterladen brauchst du eine Verbindung.
            </p>`;
        }
        downloadList.innerHTML = html;

        document.querySelectorAll('.block-laden').forEach(btn => {
            btn.addEventListener('click', () => ladeBlock(btn));
        });
    }

    async function ladeBlock(btn) {
        const id = parseInt(btn.dataset.id, 10);
        btn.disabled = true;
        btn.innerHTML = '<span class="spinner-border spinner-border-sm me-1"></span>Lade...';

        try {
            const ergebnis = await window.karteikartenSync.downloadBloecke([id]);
            await loadBlocks();
            zeichneDownloadListe();
            await updateSyncInfo();
            window.karteikartenSync.showStatus('online', `${ergebnis.karten} Karten sind jetzt offline verfügbar`);
        } catch (error) {
            console.error('Download fehlgeschlagen:', error);
            btn.disabled = false;
            btn.innerHTML = '<i class="bi bi-download me-1"></i>Laden';
            window.karteikartenSync.showStatus('error', 'Download fehlgeschlagen');
        }
    }

    // === Lernen ===

    startBtn.addEventListener('click', async () => {
        const checked = document.querySelectorAll('.block-checkbox:checked');
        const blockIds = Array.from(checked).map(cb => parseInt(cb.value, 10));
        const modus = document.getElementById('modus-select').value;

        blockSelection.classList.add('d-none');
        document.getElementById('download-section').classList.add('d-none');
        learningContainer.classList.remove('d-none');

        window.offlineLearningUI = new OfflineLearningUI('#offline-learning-container');
        await window.offlineLearningUI.start(blockIds, modus);
    });

    // === Sync ===

    async function updateSyncInfo() {
        const lastSync = await window.karteikartenDB.getMeta('lastSync');
        const pendingCount = await window.karteikartenSync.getPendingSyncCount();

        document.getElementById('last-sync').textContent = lastSync
            ? `Letzter Sync: ${new Date(lastSync).toLocaleString('de-DE')}`
            : 'Letzter Sync: Nie';

        document.getElementById('pending-sync').textContent = `Ausstehende Änderungen: ${pendingCount}`;
    }

    document.getElementById('manual-sync').addEventListener('click', async () => {
        if (navigator.onLine) {
            syncHinweis.classList.add('d-none');
            await window.karteikartenSync.syncAll();
            await loadBlocks();
            zeichneDownloadListe();
            await updateSyncInfo();
        } else {
            syncHinweis.textContent = 'Keine Internetverbindung verfügbar.';
            syncHinweis.classList.remove('d-none');
        }
    });

    // Erst abgleichen, dann zeichnen -- sonst steht beim ersten Aufruf
    // "nichts auf dem Gerät", waehrend der Abgleich noch laeuft.
    if (navigator.onLine) {
        try {
            await window.karteikartenSync.syncFromServer();
        } catch (error) {
            console.error('Abgleich beim Öffnen fehlgeschlagen:', error);
        }
    }
    updateConnectionStatus();
    await loadBlocks();
    zeichneDownloadListe();
    await updateSyncInfo();
});
