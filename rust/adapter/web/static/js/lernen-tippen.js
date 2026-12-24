// Eintippen, einzeln und kombiniert (lernen_tippen.html). Aus dem Inline-Skript der
// Django-Vorlage; die Prüfung läuft serverseitig (/api/karte/<id>/tippen/).
(function () {
    const daten = document.getElementById('lern-daten').dataset;
    const eingabeFeld = document.getElementById('eingabe');
    const rueckmeldung = document.getElementById('rueckmeldung');
    let beantwortet = false;

    function pruefen() {
        if (beantwortet || eingabeFeld.value.trim() === '') return;
        beantwortet = true;
        eingabeFeld.readOnly = true;

        fetch(daten.tippenUrl, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/x-www-form-urlencoded',
                'X-CSRFToken': getCookie('csrftoken'),
            },
            body: 'eingabe=' + encodeURIComponent(eingabeFeld.value)
                + '&richtung=' + encodeURIComponent(daten.richtung)
        })
        .then((antwort) => antwort.json())
        .then(zeigeErgebnis)
        .catch((fehler) => {
            console.error(fehler);
            window.location.reload();
        });
    }

    function zeigeErgebnis(ergebnis) {
        document.getElementById('loesung').textContent = ergebnis.loesung;
        document.getElementById('loesung-block').classList.remove('versteckt');

        document.getElementById('flashcard')
            .classList.add(ergebnis.richtig ? 'rand-richtig' : 'rand-falsch');

        eingabeFeld.classList.add(ergebnis.richtig ? 'is-valid' : 'is-invalid');
        if (ergebnis.ergebnis === 'fast') {
            rueckmeldung.className = 'form-text text-warning';
            rueckmeldung.textContent = 'Fast — genau geschrieben: ' + ergebnis.loesung;
        } else if (ergebnis.richtig) {
            rueckmeldung.className = 'form-text text-success';
            rueckmeldung.textContent = 'Richtig!';
        } else {
            rueckmeldung.className = 'form-text text-danger';
            rueckmeldung.textContent = 'Richtig wäre: ' + ergebnis.loesung;
        }

        document.getElementById('pruefen-section').classList.add('versteckt');
        const weiterKnopf = document.getElementById('weiter-btn');
        weiterKnopf.classList.add(ergebnis.richtig ? 'btn-success' : 'btn-danger');
        document.getElementById('weiter-section').classList.remove('versteckt');
        weiterKnopf.focus();
    }

    function weiter() {
        window.location.reload();
    }

    document.getElementById('pruefen').addEventListener('click', pruefen);
    document.getElementById('weiter-btn').addEventListener('click', weiter);

    // Enter prüft, der zweite Enter geht weiter — Tippen ohne Mausgriff.
    document.addEventListener('keydown', (e) => {
        if (e.key !== 'Enter') return;
        e.preventDefault();
        if (beantwortet) { weiter(); } else { pruefen(); }
    });
})();
