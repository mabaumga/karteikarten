// Abfrage eines Tests, Multiple Choice (Django: Inline-Skript in lernen_multiple_choice.html).
(function () {
    const wurzel = document.getElementById('test-abfrage');
    const optionen = document.querySelectorAll('.mc-option');
    let beantwortet = false;

    function waehlen(element) {
        if (beantwortet || !element) return;
        beantwortet = true;
        const richtig = element.dataset.korrekt === 'true';
        element.classList.add('selected');
        optionen.forEach((option) => {
            option.classList.add('ohne-zeiger');
            if (option.dataset.korrekt === 'true') {
                option.classList.add('correct');
            } else if (option === element) {
                option.classList.add('wrong');
            }
        });
        fetch(wurzel.dataset.antwortUrl, {
            method: 'POST',
            headers: {
                'Content-Type': 'application/x-www-form-urlencoded',
                'X-CSRFToken': csrftoken,
            },
            body: `richtig=${richtig}&modus=multiple_choice`,
        })
            .then((antwort) => antwort.json())
            .then(() => setTimeout(() => window.location.reload(), 1500))
            .catch((fehler) => {
                console.error(fehler);
                setTimeout(() => window.location.reload(), 1500);
            });
    }

    optionen.forEach((option) => option.addEventListener('click', () => waehlen(option)));

    document.addEventListener('keydown', (e) => {
        if (beantwortet) return;
        if (e.code === 'Digit1' || e.code === 'KeyA') waehlen(optionen[0]);
        if (e.code === 'Digit2' || e.code === 'KeyB') waehlen(optionen[1]);
        if (e.code === 'Digit3' || e.code === 'KeyC') waehlen(optionen[2]);
        if (e.code === 'Digit4' || e.code === 'KeyD') waehlen(optionen[3]);
    });
})();
