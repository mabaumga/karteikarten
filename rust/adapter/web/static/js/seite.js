// Das Inline-Skript aus base.html der Django-Fassung als Datei (CSP `script-src 'self'`,
// rust/docs/vorlagen-csp.md): CSRF-Token für Fetch-Aufrufe, Anmeldung des Service Workers,
// Offline-Hinweis. Dazu die Bestätigungen, die in Django `onclick="return confirm(…)"` waren:
// Ein Formular oder Knopf mit `data-bestaetigen="Text"` fragt vor dem Absenden nach.

// CSRF token for AJAX
function getCookie(name) {
    let cookieValue = null;
    if (document.cookie && document.cookie !== '') {
        const cookies = document.cookie.split(';');
        for (let i = 0; i < cookies.length; i++) {
            const cookie = cookies[i].trim();
            if (cookie.substring(0, name.length + 1) === (name + '=')) {
                cookieValue = decodeURIComponent(cookie.substring(name.length + 1));
                break;
            }
        }
    }
    return cookieValue;
}
const csrftoken = getCookie('csrftoken');

// Register service worker
if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('/sw.js')
        .then(reg => {
            console.log('SW registered');
            // Background Sync registrieren wenn unterstützt
            if ('sync' in reg) {
                reg.sync.register('sync-antworten');
            }
        })
        .catch(err => console.log('SW registration failed', err));
}

// Offline-Indikator (Aussehen in karteikarten.css, #offline-indicator)
function updateOfflineIndicator() {
    let indicator = document.getElementById('offline-indicator');
    if (!navigator.onLine) {
        if (!indicator) {
            indicator = document.createElement('div');
            indicator.id = 'offline-indicator';
            const symbol = document.createElement('i');
            symbol.className = 'bi bi-wifi-off me-2';
            indicator.appendChild(symbol);
            indicator.appendChild(document.createTextNode('Offline-Modus'));
            document.body.appendChild(indicator);
        }
    } else {
        if (indicator) indicator.remove();
    }
}
window.addEventListener('online', updateOfflineIndicator);
window.addEventListener('offline', updateOfflineIndicator);
updateOfflineIndicator();

// Bestätigung vor dem Absenden (ersetzt onclick="return confirm('…')"): ein Formular oder Knopf
// mit `data-bestaetigen="Text"` öffnet den Dialog #bestaetigung aus basis.html; erst „OK“
// sendet ab. Ohne Bootstrap (Skript nicht geladen) wird ohne Rückfrage gesendet.
let bestaetigt = null;
document.addEventListener('submit', (ereignis) => {
    const form = ereignis.target;
    const knopf = ereignis.submitter || null;
    const text = (knopf && knopf.dataset.bestaetigen) || form.dataset.bestaetigen;
    const dialog = document.getElementById('bestaetigung');
    if (!text || !dialog || !window.bootstrap || bestaetigt === form) {
        bestaetigt = null;
        return;
    }
    ereignis.preventDefault();
    dialog.querySelector('.modal-body').textContent = text;
    const modal = window.bootstrap.Modal.getOrCreateInstance(dialog);
    const ok = dialog.querySelector('[data-bestaetigung-ok]');
    const weiter = () => {
        ok.removeEventListener('click', weiter);
        modal.hide();
        bestaetigt = form;
        form.requestSubmit(knopf);
    };
    ok.addEventListener('click', weiter);
    dialog.addEventListener('hidden.bs.modal', () => ok.removeEventListener('click', weiter), { once: true });
    modal.show();
});

// Sofort absenden bei Änderung (ersetzt onchange="this.form.submit()")
document.addEventListener('change', (ereignis) => {
    const feld = ereignis.target;
    if (feld.matches && feld.matches('[data-sofort-senden]') && feld.form) {
        feld.form.submit();
    }
});

// Klick nicht weitergeben (ersetzt onclick="event.stopPropagation();")
document.querySelectorAll('[data-klick-stoppen]').forEach((element) => {
    element.addEventListener('click', (ereignis) => ereignis.stopPropagation());
});
