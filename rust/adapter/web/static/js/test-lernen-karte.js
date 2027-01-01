// Abfrage eines Tests, klassisch und rückwärts (Django: Inline-Skript in lernen_karte.html).
// Daten stehen als data-Attribute an #test-abfrage; Aussehen kommt aus Klassen (CSP).
(function () {
    const wurzel = document.getElementById('test-abfrage');
    const rueckseite = document.getElementById('card-back');
    const aufloesenBereich = document.getElementById('reveal-section');
    const antwortBereich = document.getElementById('answer-section');
    const karte = document.getElementById('flashcard');

    function aufloesen() {
        rueckseite.classList.remove('versteckt');
        aufloesenBereich.classList.add('versteckt');
        antwortBereich.classList.remove('versteckt');
        karte.classList.add('aufgedeckt');
        setTimeout(() => karte.classList.remove('aufgedeckt'), 150);
    }

    function antworten(richtig) {
        antwortBereich.querySelectorAll('button').forEach((knopf) => {
            knopf.disabled = true;
        });
        fetch(wurzel.dataset.antwortUrl, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/x-www-form-urlencoded',
                'X-CSRFToken': csrftoken,
            },
            body: `richtig=${richtig}&modus=${wurzel.dataset.modus}`,
        })
            .then((antwort) => antwort.json())
            .then(() => {
                karte.classList.add(richtig ? 'rand-richtig' : 'rand-falsch');
                setTimeout(() => window.location.reload(), 500);
            })
            .catch((fehler) => {
                console.error(fehler);
                window.location.reload();
            });
    }

    document.getElementById('aufloesen-knopf').addEventListener('click', aufloesen);
    antwortBereich.querySelectorAll('[data-antwort]').forEach((knopf) => {
        knopf.addEventListener('click', () => antworten(knopf.dataset.antwort === 'true'));
    });

    const antwortSichtbar = () => !antwortBereich.classList.contains('versteckt');
    document.addEventListener('keydown', (e) => {
        if (e.code === 'Space') {
            e.preventDefault();
            if (!aufloesenBereich.classList.contains('versteckt')) aufloesen();
        } else if (e.code === 'ArrowLeft' || e.code === 'KeyF') {
            if (antwortSichtbar()) antworten(false);
        } else if (e.code === 'ArrowRight' || e.code === 'KeyR') {
            if (antwortSichtbar()) antworten(true);
        }
    });
})();
