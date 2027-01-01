//! Verwaltung des Lernstoffs (Paket 5d, KK-36): Blöcke, Karten, CSV-Import, Bücher, Kapitel. Die
//! Regeln wie `lernblock_*`, `karte_*`, `csv_import`, `buch_*`, `kapitel_*` in `views.py`; der
//! Web-Adapter prüft vorher die Mitarbeiterrolle.

use crate::id::{
    BenutzerId, EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId,
};
use crate::lernstoff::{EingeordneterBlock, Karte, Lernblock};
use crate::ports::{
    Bestaende, Blockdaten, Buch, Buchdaten, Ergebnis, Kapitel, Kapiteldaten, Kartendaten, Umwelt,
};

/// Ein optionales Auswahlfeld (`_wahl`): leer oder keine Nummer heißt `None`, eine unbekannte
/// Nummer auch.
fn zahl(roh: &str) -> Option<i64> {
    if roh.is_empty() || !roh.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    roh.parse().ok()
}

// --- Blöcke --------------------------------------------------------------------------------

/// Die Bücher mit ihren Kapiteln für die Auswahl im Blockformular.
pub async fn buecher_mit_kapiteln<B: Bestaende>(b: &B) -> Ergebnis<Vec<(Buch, Vec<Kapitel>)>> {
    let mut liste = Vec::new();
    for buch in b.buecher().await? {
        let kapitel = b.kapitel_des_buchs(buch.lehrwerk.id).await?;
        liste.push((buch, kapitel));
    }
    Ok(liste)
}

/// Das Formular, wie es ankommt (`request.POST`).
#[derive(Debug, Clone, Default)]
pub struct Blockformular {
    pub name: String,
    pub beschreibung: String,
    pub lehrbuch: String,
    pub bidirektional: bool,
    pub einheit: String,
}

async fn blockdaten<B: Bestaende>(b: &B, f: &Blockformular, name: String) -> Ergebnis<Blockdaten> {
    let einheit = match zahl(&f.einheit) {
        Some(n) => b
            .kapitel(EinheitId::from_trusted(n))
            .await?
            .map(|k| k.einheit.id),
        None => None,
    };
    Ok(Blockdaten {
        name,
        beschreibung: f.beschreibung.trim().to_string(),
        lehrbuch: f.lehrbuch.trim().to_string(),
        bidirektional: f.bidirektional,
        einheit,
    })
}

/// `lernblock_create`: ohne Namen nichts (`None`), sonst der neue Block, dem Anlegenden
/// zugeordnet.
pub async fn block_anlegen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    f: &Blockformular,
) -> Ergebnis<Option<LernblockId>> {
    let name = f.name.trim().to_string();
    if name.is_empty() {
        return Ok(None);
    }
    let daten = blockdaten(b, f, name).await?;
    Ok(Some(b.block_anlegen(&daten, benutzer, u.jetzt()).await?))
}

/// `lernblock_edit`: ein leerer Name behält den alten. `None`: den Block gibt es nicht.
pub async fn block_aendern<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    id: LernblockId,
    f: &Blockformular,
) -> Ergebnis<Option<()>> {
    let Some(alt) = b.lernblock(id).await? else {
        return Ok(None);
    };
    let name = Some(f.name.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or(alt.block.name);
    let daten = blockdaten(b, f, name).await?;
    b.block_aendern(id, &daten, u.jetzt()).await?;
    Ok(Some(()))
}

pub async fn block_loeschen<B: Bestaende>(b: &B, id: LernblockId) -> Ergebnis<Option<()>> {
    if b.lernblock(id).await?.is_none() {
        return Ok(None);
    }
    b.block_loeschen(id).await?;
    Ok(Some(()))
}

// --- Karten --------------------------------------------------------------------------------

/// Eine Zeile der Kartenliste mit der Stufe des Mitarbeiters (fehlt der Stand: Stufe 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kartenzeile {
    pub karte: Karte,
    pub stufe: u8,
}

/// `icontains` in SQLite: `LIKE` vergleicht nur ASCII-Buchstaben ohne Groß und Klein.
fn enthaelt(text: &str, suche: &str) -> bool {
    text.to_ascii_lowercase()
        .contains(&suche.to_ascii_lowercase())
}

/// `karten_liste`: die Karten des Blocks, auf Wunsch gefiltert nach Begriff oder Definition.
pub async fn kartenliste<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    block: LernblockId,
    suche: &str,
) -> Ergebnis<Option<(EingeordneterBlock, Vec<Kartenzeile>)>> {
    let Some(e) = b.lernblock(block).await? else {
        return Ok(None);
    };
    let karten: Vec<Karte> = b
        .karten_des_blocks(block)
        .await?
        .into_iter()
        .filter(|k| {
            suche.is_empty() || enthaelt(&k.begriff, suche) || enthaelt(&k.definition, suche)
        })
        .collect();
    let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let staende = b.kartenstaende(benutzer, &ids).await?;
    let zeilen = karten
        .into_iter()
        .map(|karte| {
            let stufe = staende
                .iter()
                .find(|s| s.karte == karte.id)
                .map_or(1, |s| s.stufe.get());
            Kartenzeile { karte, stufe }
        })
        .collect();
    Ok(Some((e, zeilen)))
}

/// Ergebnis von Anlegen und Ändern einer Karte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kartenergebnis {
    Gespeichert {
        karte: KarteId,
        block: LernblockId,
    },
    /// „„Begriff“ gibt es in diesem Block schon.“
    Doppelt(String),
    /// Begriff oder Definition fehlt: das Formular erscheint erneut, ohne Meldung.
    Unvollstaendig,
}

fn bereinigt(d: &Kartendaten) -> Kartendaten {
    Kartendaten {
        begriff: d.begriff.trim().to_string(),
        definition: d.definition.trim().to_string(),
        beispiele: d.beispiele.trim().to_string(),
        zusatz_label: d.zusatz_label.trim().to_string(),
        zusatz_wert: d.zusatz_wert.trim().to_string(),
    }
}

/// `karte_create`. `None`: den Block gibt es nicht.
pub async fn karte_anlegen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    block: LernblockId,
    roh: &Kartendaten,
) -> Ergebnis<Option<Kartenergebnis>> {
    if b.lernblock(block).await?.is_none() {
        return Ok(None);
    }
    let d = bereinigt(roh);
    let vorhanden = b.karten_des_blocks(block).await?;
    if !d.begriff.is_empty() && vorhanden.iter().any(|k| k.begriff == d.begriff) {
        return Ok(Some(Kartenergebnis::Doppelt(d.begriff)));
    }
    if d.begriff.is_empty() || d.definition.is_empty() {
        return Ok(Some(Kartenergebnis::Unvollstaendig));
    }
    let karte = b.karte_anlegen(block, &d, u.jetzt()).await?;
    Ok(Some(Kartenergebnis::Gespeichert { karte, block }))
}

/// `karte_edit`: leere Felder behalten Begriff und Definition; Beispiele und Zusatz werden
/// übernommen, wie sie kommen. `None`: die Karte gibt es nicht.
pub async fn karte_aendern<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    id: KarteId,
    roh: &Kartendaten,
) -> Ergebnis<Option<Kartenergebnis>> {
    let Some(alt) = b.karte(id).await? else {
        return Ok(None);
    };
    let mut d = bereinigt(roh);
    if d.begriff.is_empty() {
        d.begriff = alt.begriff.clone();
    }
    if d.definition.is_empty() {
        d.definition = alt.definition.clone();
    }
    let andere = b.karten_des_blocks(alt.lernblock).await?;
    if andere.iter().any(|k| k.id != id && k.begriff == d.begriff) {
        return Ok(Some(Kartenergebnis::Doppelt(d.begriff)));
    }
    b.karte_aendern(id, &d, u.jetzt()).await?;
    Ok(Some(Kartenergebnis::Gespeichert {
        karte: id,
        block: alt.lernblock,
    }))
}

/// `karte_delete`: der Block der Karte, damit die Liste wieder erscheint.
pub async fn karte_loeschen<B: Bestaende>(b: &B, id: KarteId) -> Ergebnis<Option<LernblockId>> {
    let Some(k) = b.karte(id).await? else {
        return Ok(None);
    };
    b.karte_loeschen(id).await?;
    Ok(Some(k.lernblock))
}

// --- CSV-Import ----------------------------------------------------------------------------

/// Was der Import meldet.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Importbericht {
    pub importiert: usize,
    pub fehler: Vec<String>,
}

/// Zerlegt Text wie Pythons `csv.reader(..., delimiter=";")` (Standard-Dialekt: `"` als
/// Anführung, `""` darin als `"`, Zeilenende `\n`, `\r\n` oder `\r`; eine leere Zeile ist eine
/// leere Liste).
pub fn csv_zeilen(text: &str) -> Vec<Vec<String>> {
    let mut zeilen = Vec::new();
    let mut zeile: Vec<String> = Vec::new();
    let mut feld = String::new();
    let mut in_anfuehrung = false;
    let mut feld_begonnen = false;
    let mut zeichen = text.chars().peekable();
    while let Some(c) = zeichen.next() {
        if in_anfuehrung {
            if c == '"' {
                if zeichen.peek() == Some(&'"') {
                    feld.push('"');
                    zeichen.next();
                } else {
                    in_anfuehrung = false;
                }
            } else {
                feld.push(c);
            }
            continue;
        }
        match c {
            '"' if !feld_begonnen => {
                in_anfuehrung = true;
                feld_begonnen = true;
            }
            ';' => {
                zeile.push(std::mem::take(&mut feld));
                feld_begonnen = false;
            }
            '\r' | '\n' => {
                if c == '\r' && zeichen.peek() == Some(&'\n') {
                    zeichen.next();
                }
                if feld_begonnen || !zeile.is_empty() || !feld.is_empty() {
                    zeile.push(std::mem::take(&mut feld));
                }
                zeilen.push(std::mem::take(&mut zeile));
                feld_begonnen = false;
            }
            _ => {
                feld.push(c);
                feld_begonnen = true;
            }
        }
    }
    if feld_begonnen || !zeile.is_empty() || !feld.is_empty() {
        zeile.push(feld);
        zeilen.push(zeile);
    }
    zeilen
}

/// Pythons Meldung für ungültiges UTF-8 (`UnicodeDecodeError`), soweit sie sich nachbilden lässt.
fn dekodierfehler(roh: &[u8], e: &std::str::Utf8Error) -> String {
    let pos = e.valid_up_to();
    let byte = roh.get(pos).copied().unwrap_or(0);
    let grund = match e.error_len() {
        None => "unexpected end of data",
        Some(_) if (0x80..0xC2).contains(&byte) || byte > 0xF4 => "invalid start byte",
        Some(_) => "invalid continuation byte",
    };
    format!("'utf-8' codec can't decode byte 0x{byte:02x} in position {pos}: {grund}")
}

/// `csv_import`: Zeilen mit Begriff und Definition werden angelegt, vorhandene Begriffe
/// übersprungen (`get_or_create`), fehlerhafte Zeilen gemeldet. `None`: den Block gibt es nicht.
pub async fn csv_importieren<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    block: LernblockId,
    roh: &[u8],
    kopfzeile: bool,
) -> Ergebnis<Option<Importbericht>> {
    if b.lernblock(block).await?.is_none() {
        return Ok(None);
    }
    let mut bericht = Importbericht::default();
    let text = match std::str::from_utf8(roh) {
        Ok(t) => t,
        Err(e) => {
            bericht.fehler.push(format!(
                "Fehler beim Lesen der Datei: {}",
                dekodierfehler(roh, &e)
            ));
            return Ok(Some(bericht));
        }
    };
    let mut begriffe: Vec<String> = b
        .karten_des_blocks(block)
        .await?
        .into_iter()
        .map(|k| k.begriff)
        .collect();
    for (i, zeile) in csv_zeilen(text).into_iter().enumerate() {
        if i == 0 && kopfzeile {
            continue;
        }
        if zeile.len() < 2 {
            bericht.fehler.push(format!(
                "Zeile {}: Mindestens Begriff und Definition erforderlich",
                i + 1
            ));
            continue;
        }
        let feld = |n: usize| zeile.get(n).map_or("", |s| s.trim()).to_string();
        let d = Kartendaten {
            begriff: feld(0),
            definition: feld(1),
            beispiele: feld(2),
            zusatz_label: feld(3),
            zusatz_wert: feld(4),
        };
        if d.begriff.is_empty() || d.definition.is_empty() {
            bericht
                .fehler
                .push(format!("Zeile {}: Begriff oder Definition leer", i + 1));
            continue;
        }
        if begriffe.contains(&d.begriff) {
            continue;
        }
        b.karte_anlegen(block, &d, u.jetzt()).await?;
        begriffe.push(d.begriff);
        bericht.importiert += 1;
    }
    Ok(Some(bericht))
}

// --- Bücher und Kapitel ----------------------------------------------------------------------

/// Ein Buch in der Liste und auf seiner Seite, mit angezeigtem Schulfach und Stufe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buchansicht {
    pub buch: Buch,
    pub schulfach: Option<String>,
    pub jahrgangsstufe: Option<String>,
    pub anzahl_kapitel: usize,
}

async fn ansicht<B: Bestaende>(b: &B, buch: Buch) -> Ergebnis<Buchansicht> {
    let lw = &buch.lehrwerk;
    let schulfach = match lw.schulfach {
        Some(id) => b
            .schulfaecher()
            .await?
            .into_iter()
            .find(|f| f.id == id)
            .map(|f| f.name),
        None => None,
    };
    let jahrgangsstufe = match lw.jahrgangsstufe {
        Some(id) => b
            .jahrgangsstufen()
            .await?
            .into_iter()
            .find(|s| s.id == id)
            .map(|s| s.anzeige()),
        None => None,
    };
    let anzahl_kapitel = b.kapitel_des_buchs(lw.id).await?.len();
    Ok(Buchansicht {
        buch,
        schulfach,
        jahrgangsstufe,
        anzahl_kapitel,
    })
}

/// `buecher`: alle Bücher und die Zahl der Blöcke ohne Kapitel.
pub async fn buecherliste<B: Bestaende>(b: &B) -> Ergebnis<(Vec<Buchansicht>, usize)> {
    let mut liste = Vec::new();
    for buch in b.buecher().await? {
        liste.push(ansicht(b, buch).await?);
    }
    let ohne = b
        .lernbloecke()
        .await?
        .iter()
        .filter(|e| e.block.einheit.is_none())
        .count();
    Ok((liste, ohne))
}

pub async fn buch<B: Bestaende>(b: &B, id: LehrwerkId) -> Ergebnis<Option<Buch>> {
    Ok(b.buecher().await?.into_iter().find(|x| x.lehrwerk.id == id))
}

/// Ein Kapitel auf der Buchseite mit seinen Blöcken (nach Name) und deren Kartenzahl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kapitelansicht {
    pub kapitel: Kapitel,
    pub bloecke: Vec<(Lernblock, usize)>,
}

async fn bloecke_der_einheit<B: Bestaende>(b: &B, einheit: EinheitId) -> Ergebnis<Vec<Lernblock>> {
    Ok(b.lernbloecke()
        .await?
        .into_iter()
        .filter(|e| e.block.einheit == Some(einheit))
        .map(|e| e.block)
        .collect())
}

/// `buch_detail`.
pub async fn buchseite<B: Bestaende>(
    b: &B,
    id: LehrwerkId,
) -> Ergebnis<Option<(Buchansicht, Vec<Kapitelansicht>)>> {
    let Some(buch) = buch(b, id).await? else {
        return Ok(None);
    };
    let mut kapitel = Vec::new();
    for k in b.kapitel_des_buchs(id).await? {
        let mut bloecke = Vec::new();
        for block in bloecke_der_einheit(b, k.einheit.id).await? {
            let n = b.karten_des_blocks(block.id).await?.len();
            bloecke.push((block, n));
        }
        kapitel.push(Kapitelansicht {
            kapitel: k,
            bloecke,
        });
    }
    Ok(Some((ansicht(b, buch).await?, kapitel)))
}

/// Das Buchformular, wie es ankommt.
#[derive(Debug, Clone, Default)]
pub struct Buchformular {
    pub name: String,
    pub band: String,
    pub verlag: String,
    pub schulfach: String,
    pub jahrgangsstufe: String,
}

/// `_buch_speichern`: `Ok(id)` oder der Fehlertext. `ziel` ist das zu ändernde Buch (`None`:
/// neu anlegen).
pub async fn buch_speichern<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    ziel: Option<LehrwerkId>,
    f: &Buchformular,
) -> Ergebnis<Result<LehrwerkId, String>> {
    let name = f.name.trim().to_string();
    if name.is_empty() {
        return Ok(Err("Das Buch braucht einen Namen.".into()));
    }
    let band = f.band.trim().to_string();
    let buecher = b.buecher().await?;
    if buecher
        .iter()
        .any(|x| x.lehrwerk.name == name && x.lehrwerk.band == band && Some(x.lehrwerk.id) != ziel)
    {
        return Ok(Err(format!("„{name}“ mit diesem Band gibt es schon.")));
    }
    let schulfach = match zahl(&f.schulfach) {
        Some(n) => b
            .schulfaecher()
            .await?
            .into_iter()
            .find(|s| s.id == SchulfachId::from_trusted(n))
            .map(|s| s.id),
        None => None,
    };
    let jahrgangsstufe = match zahl(&f.jahrgangsstufe) {
        Some(n) => b
            .jahrgangsstufen()
            .await?
            .into_iter()
            .find(|s| s.id == JahrgangsstufeId::from_trusted(n))
            .map(|s| s.id),
        None => None,
    };
    let daten = Buchdaten {
        name,
        band,
        verlag: f.verlag.trim().to_string(),
        schulfach,
        jahrgangsstufe,
    };
    match ziel {
        Some(id) => {
            b.buch_aendern(id, &daten).await?;
            Ok(Ok(id))
        }
        None => Ok(Ok(b.buch_anlegen(&daten, u.jetzt()).await?)),
    }
}

/// `buch_loeschen`: nur ohne Kapitel mit Blöcken. `Ok(name)` gelöscht, `Err(text)` abgelehnt.
pub async fn buch_loeschen<B: Bestaende>(
    b: &B,
    id: LehrwerkId,
) -> Ergebnis<Option<Result<String, String>>> {
    let Some(buch) = buch(b, id).await? else {
        return Ok(None);
    };
    let mut belegt = Vec::new();
    for k in b.kapitel_des_buchs(id).await? {
        if !bloecke_der_einheit(b, k.einheit.id).await?.is_empty() {
            belegt.push(k.einheit.name);
        }
    }
    let name = buch.lehrwerk.anzeige();
    if !belegt.is_empty() {
        return Ok(Some(Err(format!(
            "„{name}“ hat noch Kapitel mit Lernblöcken ({}). Erst die Blöcke umhängen.",
            belegt.join(", ")
        ))));
    }
    b.buch_loeschen(id).await?;
    Ok(Some(Ok(name)))
}

/// Das Kapitelformular, wie es ankommt.
#[derive(Debug, Clone, Default)]
pub struct Kapitelformular {
    pub name: String,
    pub beschreibung: String,
    pub reihenfolge: String,
}

/// `_kapitel_speichern` für ein neues Kapitel (`ziel = None`, im Buch `buch`) oder ein
/// vorhandenes. `Ok(name)` gespeichert, `Err(text)` abgelehnt.
pub async fn kapitel_speichern<B: Bestaende>(
    b: &B,
    buch: LehrwerkId,
    ziel: Option<EinheitId>,
    f: &Kapitelformular,
) -> Ergebnis<Result<String, String>> {
    let name = f.name.trim().to_string();
    if name.is_empty() {
        return Ok(Err("Das Kapitel braucht einen Namen.".into()));
    }
    let andere = b.kapitel_des_buchs(buch).await?;
    if andere
        .iter()
        .any(|k| k.einheit.name == name && Some(k.einheit.id) != ziel)
    {
        return Ok(Err(format!("„{name}“ gibt es in diesem Buch schon.")));
    }
    let daten = Kapiteldaten {
        name: name.clone(),
        beschreibung: f.beschreibung.trim().to_string(),
        reihenfolge: zahl(f.reihenfolge.trim()).unwrap_or(0),
    };
    match ziel {
        Some(id) => b.kapitel_aendern(id, &daten).await?,
        None => {
            b.kapitel_anlegen(buch, &daten).await?;
        }
    }
    Ok(Ok(name))
}

/// `kapitel_loeschen`: nur ohne Blöcke. `None`: gibt es nicht; sonst das Buch und
/// `Ok(name)` bzw. `Err(text)`.
pub async fn kapitel_loeschen<B: Bestaende>(
    b: &B,
    id: EinheitId,
) -> Ergebnis<Option<(LehrwerkId, Result<String, String>)>> {
    let Some(k) = b.kapitel(id).await? else {
        return Ok(None);
    };
    let buch = k.einheit.lehrwerk;
    let anzahl = bloecke_der_einheit(b, id).await?.len();
    if anzahl > 0 {
        return Ok(Some((
            buch,
            Err(format!(
                "„{}“ trägt noch {anzahl} Lernblöcke. Erst die Blöcke umhängen.",
                k.einheit.name
            )),
        )));
    }
    b.kapitel_loeschen(id).await?;
    Ok(Some((buch, Ok(k.einheit.name))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_wie_python() {
        assert_eq!(
            csv_zeilen("a;b\r\n\"x;y\";\"z\"\"q\"\n\nc"),
            vec![
                vec!["a".to_string(), "b".into()],
                vec!["x;y".into(), "z\"q".into()],
                vec![],
                vec!["c".into()],
            ]
        );
        assert_eq!(
            csv_zeilen("a;\n"),
            vec![vec!["a".to_string(), String::new()]]
        );
        assert!(csv_zeilen("").is_empty());
    }

    #[test]
    #[allow(invalid_from_utf8)] // Absicht: ungültiges UTF-8 wie in einer Latin-1-Datei
    fn utf8_meldung_wie_python() {
        let roh: &[u8] = &[b'H', b'a', b'u', b's', b';', b'h', 0xe4, b'u'];
        let Err(e) = std::str::from_utf8(roh) else {
            panic!("kein Fehler");
        };
        assert_eq!(
            dekodierfehler(roh, &e),
            "'utf-8' codec can't decode byte 0xe4 in position 6: invalid continuation byte"
        );
    }
}
