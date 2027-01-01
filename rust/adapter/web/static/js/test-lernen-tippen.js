// Abfrage eines Tests, Eintippen (Django: Inline-Skript in lernen_tippen.html).
(function () {
    const wurzel = document.getElementById('test-abfrage');
    const eingabeFeld = document.getElementById('eingabe');
    const rueckmeldung = document.getElementById('rueckmeldung');
    const weiterKnopf = document.getElementById('weiter-btn');
    let beantwortet = false;

    function zeigeErgebnis(daten) {
        document.getElementById('loesung').textContent = daten.loesung;
        document.getElementById('loesung-block').classList.remove('versteckt');
        document.getElementById('flashcard').classList.add(daten.richtig ? 'rand-richtig' : 'rand-falsch');

        eingabeFeld.classList.add(daten.richtig ? 'is-valid' : 'is-invalid');
        if (daten.ergebnis === 'fast') {
            rueckmeldung.className = 'form-text text-warning';
            rueckmeldung.textContent = 'Fast — genau geschrieben: ' + daten.loesung;
        } else if (daten.richtig) {
            rueckmeldung.className = 'form-text text-success';
            rueckmeldung.textContent = 'Richtig!';
        } else {
            rueckmeldung.className = 'form-text text-danger';
            rueckmeldung.textContent = 'Richtig wäre: ' + daten.loesung;
        }

        document.getElementById('pruefen-section').classList.add('versteckt');
        weiterKnopf.classList.add(daten.richtig ? 'btn-success' : 'btn-danger');
        document.getElementById('weiter-section').classList.remove('versteckt');
        weiterKnopf.focus();
    }

    function pruefen() {
        if (beantwortet || eingabeFeld.value.trim() === '') return;
        beantwortet = true;
        eingabeFeld.readOnly = true;
        fetch(wurzel.dataset.tippenUrl, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/x-www-form-urlencoded',
                'X-CSRFToken': csrftoken,
            },
            body: 'eingabe=' + encodeURIComponent(eingabeFeld.value) + '&richtung=',
        })
            .then((antwort) => antwort.json())
            .then(zeigeErgebnis)
            .catch((fehler) => {
                console.error(fehler);
                window.location.reload();
            });
    }

    function weiter() {
        window.location.reload();
    }

    document.getElementById('pruefen-knopf').addEventListener('click', pruefen);
    weiterKnopf.addEventListener('click', weiter);

    // Enter prüft, der zweite Enter geht weiter — Tippen ohne Mausgriff.
    document.addEventListener('keydown', (e) => {
        if (e.key !== 'Enter') return;
        e.preventDefault();
        if (beantwortet) { weiter(); } else { pruefen(); }
    });
})();
