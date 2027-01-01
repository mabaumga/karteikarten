// Blockauswahl für „Alles zusammen üben“ (lernen_kombiniert_auswahl.html). Aus dem
// Inline-Skript der Django-Vorlage; statt eines Dialogs steht der Hinweis in #hinweis (CSP).
(function () {
    const alleKasten = document.getElementById('selectAll');
    const kaesten = () => Array.from(document.querySelectorAll('.block-checkbox'));
    const hinweis = document.getElementById('hinweis');

    function alleStand() {
        const alle = kaesten();
        if (alle.length > 0) {
            alleKasten.checked = alle.every(kasten => kasten.checked);
        }
    }

    alleKasten.addEventListener('change', () => {
        kaesten().forEach(kasten => { kasten.checked = alleKasten.checked; });
        hinweis.classList.add('d-none');
    });
    kaesten().forEach(kasten => kasten.addEventListener('change', () => {
        alleStand();
        hinweis.classList.add('d-none');
    }));

    document.getElementById('los')?.addEventListener('click', () => {
        const gewaehlt = kaesten().filter(kasten => kasten.checked).map(kasten => kasten.value);
        if (gewaehlt.length === 0) {
            hinweis.textContent = 'Bitte wähle mindestens einen Lernblock aus.';
            hinweis.classList.remove('d-none');
            return;
        }
        window.location.href = document.getElementById('kombiniertForm').dataset.modusUrl
            + '?bloecke=' + gewaehlt.join(',');
    });

    alleStand();
})();
