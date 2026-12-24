// Kartenauswahl (kartenauswahl.html): Zähler, Stufen-Kästchen, Schnellwahl und Suche. Aus dem
// Inline-Skript der Django-Vorlage (CSP).
const boxen = () => Array.from(document.querySelectorAll('.auswahl-box'));

function zaehlen() {
    const anzahl = document.getElementById('anzahl-gewaehlt');
    if (!anzahl) return;
    anzahl.textContent = boxen().filter(box => box.checked).length;

    document.querySelectorAll('.gruppen-zaehler').forEach(zaehler => {
        const stufe = zaehler.dataset.stufe;
        const inGruppe = boxen().filter(box => box.dataset.stufe === stufe);
        const gewaehlt = inGruppe.filter(box => box.checked).length;
        zaehler.textContent = `${gewaehlt} / ${inGruppe.length}`;

        const gruppenBox = document.querySelector(`.gruppen-box[data-stufe="${stufe}"]`);
        gruppenBox.checked = gewaehlt === inGruppe.length;
        gruppenBox.indeterminate = gewaehlt > 0 && gewaehlt < inGruppe.length;
    });
}

function alleSetzen(wert) {
    boxen().forEach(box => { box.checked = wert; });
    zaehlen();
}

function nachBedingung(pruefung) {
    boxen().forEach(box => {
        box.checked = pruefung(box.closest('.karte-zeile').dataset);
    });
    zaehlen();
}

const aktionen = {
    problem: () => nachBedingung(daten => Number(daten.falsch) > 0),
    faellige: () => nachBedingung(daten => daten.faellig === '1'),
    alle: () => alleSetzen(true),
    keine: () => alleSetzen(false),
};
document.querySelectorAll('[data-aktion]').forEach(knopf => {
    knopf.addEventListener('click', () => aktionen[knopf.dataset.aktion]());
});

document.getElementById('auswahl-form').addEventListener('change', event => {
    if (event.target.classList.contains('gruppen-box')) {
        const stufe = event.target.dataset.stufe;
        boxen()
            .filter(box => box.dataset.stufe === stufe)
            .forEach(box => { box.checked = event.target.checked; });
    }
    zaehlen();
});

// Suche blendet Zeilen aus, aendert aber nie die Auswahl — sonst waere nach dem
// Tippen unklar, was noch gewaehlt ist.
document.getElementById('suche')?.addEventListener('input', event => {
    const begriff = event.target.value.trim().toLowerCase();
    document.querySelectorAll('.karte-zeile').forEach(zeile => {
        zeile.hidden = begriff !== '' && !zeile.dataset.suchtext.includes(begriff);
    });
    document.querySelectorAll('.gruppe').forEach(gruppe => {
        const sichtbar = gruppe.querySelectorAll('.karte-zeile:not([hidden])').length;
        gruppe.hidden = sichtbar === 0;
    });
});

zaehlen();
