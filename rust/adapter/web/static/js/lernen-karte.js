// Klassische und Rückwärts-Abfrage, einzeln und kombiniert (lernen_karte.html,
// lernen_kombiniert_karte.html). Aus dem Inline-Skript der Django-Vorlagen; Daten kommen als
// data-Attribute von #lern-daten (CSP, rust/docs/vorlagen-csp.md).
(function () {
    const daten = document.getElementById('lern-daten').dataset;
    const aufloesenBereich = document.getElementById('reveal-section');
    const antwortBereich = document.getElementById('answer-section');
    const karte = document.getElementById('flashcard');
    const sichtbar = (element) => !element.classList.contains('versteckt');

    function aufloesen() {
        document.getElementById('card-back').classList.remove('versteckt');
        aufloesenBereich.classList.add('versteckt');
        antwortBereich.classList.remove('versteckt');

        karte.classList.add('skaliert');
        setTimeout(() => karte.classList.remove('skaliert'), 150);
    }

    function weiter() {
        if (daten.weiterUrl) {
            window.location.href = daten.weiterUrl;
        } else {
            window.location.reload();
        }
    }

    function antworten(richtig) {
        antwortBereich.querySelectorAll('button').forEach((knopf) => { knopf.disabled = true; });

        fetch(daten.antwortUrl, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/x-www-form-urlencoded',
                'X-CSRFToken': getCookie('csrftoken'),
            },
            body: `richtig=${richtig}&modus=${daten.modus}`
        })
        .then((antwort) => antwort.json())
        .then(() => {
            karte.classList.add(richtig ? 'rand-richtig' : 'rand-falsch');
            setTimeout(weiter, 500);
        })
        .catch((fehler) => {
            console.error(fehler);
            weiter();
        });
    }

    document.getElementById('aufloesen').addEventListener('click', aufloesen);
    antwortBereich.querySelectorAll('[data-richtig]').forEach((knopf) => {
        knopf.addEventListener('click', () => antworten(knopf.dataset.richtig === 'true'));
    });

    // Tastenkürzel
    document.addEventListener('keydown', (e) => {
        if (e.code === 'Space') {
            e.preventDefault();
            if (sichtbar(aufloesenBereich)) aufloesen();
        } else if (e.code === 'ArrowLeft' || e.code === 'KeyF') {
            if (sichtbar(antwortBereich)) antworten(false);
        } else if (e.code === 'ArrowRight' || e.code === 'KeyR') {
            if (sichtbar(antwortBereich)) antworten(true);
        }
    });
})();
