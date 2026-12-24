// Blockauswahl (meine_lernbloecke.html): Zähler und Kapitel-Kästchen. Aus dem Inline-Skript der
// Django-Vorlage übernommen (CSP).
const blockBoxen = () => Array.from(document.querySelectorAll('.block-box'));

function zaehlen() {
    const anzahl = document.getElementById('anzahl-gewaehlt');
    if (!anzahl) return;
    anzahl.textContent = blockBoxen().filter(box => box.checked).length;

    document.querySelectorAll('.kapitel-zaehler').forEach(zaehler => {
        const schluessel = zaehler.dataset.kapitel;
        const boxen = blockBoxen().filter(box => box.dataset.kapitel === schluessel);
        const gewaehlt = boxen.filter(box => box.checked).length;
        zaehler.textContent = `${gewaehlt} / ${boxen.length}`;

        const kapitelBox = document.querySelector(`.kapitel-box[data-kapitel="${schluessel}"]`);
        kapitelBox.checked = gewaehlt === boxen.length && boxen.length > 0;
        kapitelBox.indeterminate = gewaehlt > 0 && gewaehlt < boxen.length;
    });

    document.querySelectorAll('.buch').forEach(buch => {
        const boxen = Array.from(buch.querySelectorAll('.block-box'));
        const gewaehlt = boxen.filter(box => box.checked).length;
        const zaehler = buch.querySelector('.buch-zaehler');
        zaehler.textContent = `${gewaehlt} / ${boxen.length}`;
        zaehler.classList.toggle('text-bg-primary', gewaehlt > 0);
        zaehler.classList.toggle('text-bg-secondary', gewaehlt === 0);
    });
}

document.getElementById('baum-form')?.addEventListener('change', event => {
    if (event.target.classList.contains('kapitel-box')) {
        const schluessel = event.target.dataset.kapitel;
        blockBoxen()
            .filter(box => box.dataset.kapitel === schluessel)
            .forEach(box => { box.checked = event.target.checked; });
    }
    zaehlen();
});

zaehlen();
