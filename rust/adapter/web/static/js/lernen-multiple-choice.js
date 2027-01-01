// Multiple Choice, einzeln (Karten als div.mc-option) und kombiniert (Knöpfe .option-btn).
// Aus den Inline-Skripten von lernen_multiple_choice.html und lernen_kombiniert_mc.html.
// Kombiniert ist, wo #lern-daten eine weiter-url trägt: dort geht es mit Adresse weiter, nach
// 1 s, mit den Tasten 1 bis 4; einzeln mit Neuladen nach 1,5 s und den Tasten 1 bis 4 oder A bis D.
(function () {
    const daten = document.getElementById('lern-daten').dataset;
    const kombiniert = Boolean(daten.weiterUrl);
    const optionen = Array.from(document.querySelectorAll('#options [data-korrekt]'));
    const wartezeit = kombiniert ? 1000 : 1500;
    let beantwortet = false;

    function weiter() {
        if (kombiniert) {
            window.location.href = daten.weiterUrl;
        } else {
            window.location.reload();
        }
    }

    function waehlen(element) {
        if (beantwortet || !element) return;
        beantwortet = true;
        const richtig = element.dataset.korrekt === 'true';

        if (kombiniert) {
            optionen.forEach((knopf) => {
                knopf.disabled = true;
                if (knopf.dataset.korrekt === 'true') {
                    knopf.classList.remove('btn-outline-primary');
                    knopf.classList.add('btn-success');
                } else if (knopf === element && !richtig) {
                    knopf.classList.remove('btn-outline-primary');
                    knopf.classList.add('btn-danger');
                }
            });
        } else {
            element.classList.add('selected');
            optionen.forEach((option) => {
                option.classList.add('keine-klicks');
                if (option.dataset.korrekt === 'true') {
                    option.classList.add('correct');
                } else if (option === element) {
                    option.classList.add('wrong');
                }
            });
        }

        fetch(daten.antwortUrl, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/x-www-form-urlencoded',
                'X-CSRFToken': getCookie('csrftoken'),
            },
            body: `richtig=${richtig}&modus=multiple_choice`
        })
        .then((antwort) => antwort.json())
        .then(() => setTimeout(weiter, wartezeit))
        .catch((fehler) => {
            console.error(fehler);
            setTimeout(weiter, wartezeit);
        });
    }

    optionen.forEach((option) => option.addEventListener('click', () => waehlen(option)));

    document.addEventListener('keydown', (e) => {
        if (beantwortet) return;
        if (kombiniert) {
            const nummer = parseInt(e.key, 10);
            if (nummer >= 1 && nummer <= 4) waehlen(optionen[nummer - 1]);
            return;
        }
        if (e.code === 'Digit1' || e.code === 'KeyA') waehlen(optionen[0]);
        if (e.code === 'Digit2' || e.code === 'KeyB') waehlen(optionen[1]);
        if (e.code === 'Digit3' || e.code === 'KeyC') waehlen(optionen[2]);
        if (e.code === 'Digit4' || e.code === 'KeyD') waehlen(optionen[3]);
    });
})();
