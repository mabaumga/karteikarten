//! Paket 5f der Welle 5 (KK-18, KK-40): Lerninhalte per JSON-Upload für Mitarbeiter. Ersetzt den
//! Import-Ordner der Django-Fassung (Scheduler entfällt). Drei Schritte:
//!
//! 1. `/lerninhalte/hochladen/`: Formular; die Datei wird geprüft (Größe, Endung `.json`, UTF-8,
//!    Schema streng, `lerninhalt::lesen`), der Plan gerechnet und als **Entwurf** des Kontos im
//!    Arbeitsspeicher abgelegt (Entscheidung E10), dann weiter zur Vorschau.
//! 2. `/lerninhalte/vorschau/`: Zähler und Blöcke; Einspielen mit oder ohne Entfernen der Karten,
//!    die in der Datei fehlen. Entfernen braucht ein angekreuztes Feld (keine `confirm()`-Rückfrage).
//! 3. `/lerninhalte/einspielen/` (nur POST) prüft das Token des Entwurfs und spielt ein; hat sich
//!    der Bestand inzwischen geändert, zeigt die Vorschau den neuen Stand. Danach
//!    `/lerninhalte/ergebnis/`.
//!
//! Die Datei wird nie gespeichert; ihr Name nur bereinigt (ohne Pfad, ohne Steuerzeichen) gezeigt
//! und protokolliert. Meldungen nennen nie den Inhalt der Datei.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use askama::Template;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::response::Response;
use axum::routing::any;
use karteikarten_domain::anwendung::einspielen::{
    Einspielausgang, Herkunft, Vorschau, Zaehler, zaehlen,
};
use karteikarten_domain::id::{BenutzerId, LehrwerkId};
use karteikarten_domain::lerninhalt::{self, GROESSTE_DATEI, Lerninhalt};
use karteikarten_domain::ports::{Bestaende, Bezug, Einspielplan, Fehler, Umwelt};
use sha2::{Digest, Sha256};

use crate::rahmen::{Rahmen, Seite, Sitzungsdaten, felder, mitarbeiter, umleiten};
use crate::schutz::zufall;
use crate::{Angemeldet, Dateien, Routen, Zustand, seiten};

const HOCHLADEN: &str = "/lerninhalte/hochladen/";
const VORSCHAU: &str = "/lerninhalte/vorschau/";
const ERGEBNIS: &str = "/lerninhalte/ergebnis/";
/// Feldname der Datei im Formular.
const DATEIFELD: &str = "datei";
/// So lange gilt ein Entwurf (danach neu hochladen).
const GUELTIG: Duration = Duration::from_secs(30 * 60);

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    vec![
        (HOCHLADEN, any(hochladen::<B, U>)),
        (VORSCHAU, any(vorschau::<B, U>)),
        ("/lerninhalte/einspielen/", any(einspielen::<B, U>)),
        (ERGEBNIS, any(ergebnis::<B, U>)),
    ]
}

// --- Entwürfe ------------------------------------------------------------------------------

/// Eine geprüfte Datei mit ihrer Vorschau, bis sie eingespielt oder ersetzt wird.
struct Entwurf {
    token: String,
    inhalt: Lerninhalt,
    herkunft: Herkunft,
    vorschau: Vorschau,
}

enum Eintrag {
    Entwurf(Box<Entwurf>),
    Ergebnis {
        plan: Box<Einspielplan>,
        buch: LehrwerkId,
    },
}

type Ablage = BTreeMap<BenutzerId, (Instant, Eintrag)>;

/// Je Konto höchstens ein Eintrag (der letzte Upload gilt); verfällt nach [`GUELTIG`].
#[derive(Default)]
pub(crate) struct Entwuerfe(Mutex<Ablage>);

impl Entwuerfe {
    fn sperren(&self) -> Result<MutexGuard<'_, Ablage>, Response> {
        self.0
            .lock()
            .map_err(|_| seiten::fehler_500(&Fehler("Entwürfe: Sperre vergiftet".into())))
    }

    fn ablegen(&self, konto: BenutzerId, eintrag: Eintrag) -> Result<(), Response> {
        let mut m = self.sperren()?;
        m.retain(|_, (seit, _)| seit.elapsed() < GUELTIG);
        m.insert(konto, (Instant::now(), eintrag));
        Ok(())
    }

    fn nehmen(&self, konto: BenutzerId) -> Result<Option<Eintrag>, Response> {
        let mut m = self.sperren()?;
        Ok(m.remove(&konto)
            .filter(|(seit, _)| seit.elapsed() < GUELTIG)
            .map(|(_, e)| e))
    }

    /// Wendet `f` auf den gültigen Eintrag an, ohne ihn zu entnehmen.
    fn mit<T>(
        &self,
        konto: BenutzerId,
        f: impl FnOnce(&Eintrag) -> T,
    ) -> Result<Option<T>, Response> {
        let m = self.sperren()?;
        Ok(m.get(&konto)
            .filter(|(seit, _)| seit.elapsed() < GUELTIG)
            .map(|(_, e)| f(e)))
    }
}

fn neues_token() -> Option<String> {
    zufall().map(|z| z.iter().map(|b| format!("{b:02x}")).collect())
}

/// Der Dateiname ohne Pfad und Steuerzeichen, höchstens 255 Zeichen; `None`, wenn er nicht auf
/// `.json` endet.
pub(crate) fn dateiname(roh: &str) -> Option<String> {
    let letzter = roh.rsplit(['/', '\\']).next().unwrap_or("");
    let name: String = letzter
        .chars()
        .filter(|c| !c.is_control())
        .take(255)
        .collect();
    let name = name.trim().to_string();
    let endung_passt = name.len() > ".json".len() && name.to_lowercase().ends_with(".json");
    endung_passt.then_some(name)
}

fn hash(roh: &[u8]) -> String {
    Sha256::digest(roh)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

// --- Seiten --------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "lerninhalt_hochladen.html")]
struct HochladenT {
    r: Rahmen,
    fehler: Option<String>,
    groesste_mb: usize,
}

async fn hochladen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let mut fehler = None;
    if anfrage.method() == Method::POST {
        match pruefen(&anfrage) {
            Err(text) => fehler = Some(text),
            Ok((inhalt, herkunft)) => {
                let vorschau = oder_500!(z.anwendung.einspiel_vorschau(&inhalt, &herkunft));
                let Some(token) = neues_token() else {
                    return seiten::fehler_500(&Fehler("kein Zufall".into()));
                };
                let entwurf = Entwurf {
                    token,
                    inhalt,
                    herkunft,
                    vorschau,
                };
                if let Err(r) = z
                    .entwuerfe
                    .ablegen(a.konto.benutzer.id, Eintrag::Entwurf(Box::new(entwurf)))
                {
                    return r;
                }
                return seiten::umleitung(VORSCHAU);
            }
        }
    }
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_meldungen()
        .zeigen(|r| {
            HochladenT {
                r,
                fehler,
                groesste_mb: GROESSTE_DATEI / (1024 * 1024),
            }
            .render()
        })
        .await
}

/// Datei aus dem Formular holen und prüfen: der Fehlertext oder Inhalt und Herkunft.
fn pruefen(anfrage: &Request) -> Result<(Lerninhalt, Herkunft), String> {
    let dateien = anfrage
        .extensions()
        .get::<Dateien>()
        .cloned()
        .unwrap_or_default();
    let Some((name, roh)) = dateien.datei_mit_namen(DATEIFELD) else {
        return Err("Bitte eine Datei auswählen.".into());
    };
    let Some(dateiname) = dateiname(name) else {
        return Err("Bitte eine JSON-Datei (Endung .json) hochladen.".into());
    };
    if roh.is_empty() {
        return Err("Die Datei ist leer.".into());
    }
    let inhalt = lerninhalt::lesen(roh).map_err(|f| f.0)?;
    Ok((
        inhalt,
        Herkunft {
            dateiname,
            hash: hash(roh),
        },
    ))
}

/// Eine Zeile der Blocktabelle.
struct Blockzeile {
    kapitel: String,
    name: String,
    neu: bool,
    karten_neu: usize,
    geaendert: usize,
    unveraendert: usize,
    fehlend: usize,
}

/// Eine Karte, die in der Datei fehlt.
struct Fehlzeile {
    block: String,
    begriff: String,
    lernstaende: usize,
    antworten: usize,
}

/// Was Vorschau und Ergebnis über den Plan zeigen.
struct Planansicht {
    buch: String,
    schulfach: String,
    schulfach_neu: bool,
    jahrgangsstufe: Option<i64>,
    z: Zaehler,
    bloecke: Vec<Blockzeile>,
    fehlende: Vec<Fehlzeile>,
}

fn planansicht(
    plan: &Einspielplan,
    stufen: &[(i64, i64)],
    faecher: &[(i64, String)],
) -> Planansicht {
    let p = &plan.buch;
    let buch = if p.band.is_empty() {
        p.name.clone()
    } else {
        format!("{} Band {}", p.name, p.band)
    };
    let (schulfach, schulfach_neu) = match &p.schulfach {
        Bezug::Neu(n) => (n.clone(), true),
        Bezug::Vorhanden(id) => (
            faecher
                .iter()
                .find(|(i, _)| *i == id.get())
                .map(|(_, n)| n.clone())
                .unwrap_or_default(),
            false,
        ),
    };
    let jahrgangsstufe = match &p.jahrgangsstufe {
        None => None,
        Some(Bezug::Neu(s)) => Some(*s),
        Some(Bezug::Vorhanden(id)) => stufen.iter().find(|(i, _)| *i == id.get()).map(|(_, s)| *s),
    };
    let mut bloecke = Vec::new();
    let mut fehlende = Vec::new();
    for k in &plan.kapitel {
        for b in &k.bloecke {
            bloecke.push(Blockzeile {
                kapitel: k.name.clone(),
                name: b.name.clone(),
                neu: b.id.is_none(),
                karten_neu: b.neu.len(),
                geaendert: b.aendern.len(),
                unveraendert: b.unveraendert.len(),
                fehlend: b.fehlend.len(),
            });
            fehlende.extend(b.fehlend.iter().map(|f| Fehlzeile {
                block: b.name.clone(),
                begriff: f.begriff.clone(),
                lernstaende: f.lernstaende,
                antworten: f.antworten,
            }));
        }
    }
    Planansicht {
        buch,
        schulfach,
        schulfach_neu,
        jahrgangsstufe,
        z: zaehlen(plan),
        bloecke,
        fehlende,
    }
}

async fn ansicht<B: Bestaende, U: Umwelt>(
    z: &Zustand<B, U>,
    plan: &Einspielplan,
) -> Result<Planansicht, Fehler> {
    let stufen: Vec<(i64, i64)> = z
        .anwendung
        .jahrgangsstufen()
        .await?
        .into_iter()
        .map(|s| (s.id.get(), s.stufe))
        .collect();
    let faecher: Vec<(i64, String)> = z
        .anwendung
        .schulfaecher()
        .await?
        .into_iter()
        .map(|f| (f.id.get(), f.name))
        .collect();
    Ok(planansicht(plan, &stufen, &faecher))
}

#[derive(Template)]
#[template(path = "lerninhalt_vorschau.html")]
struct VorschauT {
    r: Rahmen,
    token: String,
    dateiname: String,
    v: Planansicht,
    doppelte: Vec<String>,
}

async fn vorschau<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let gezeigt = match z.entwuerfe.mit(a.konto.benutzer.id, |e| match e {
        Eintrag::Entwurf(e) => Some((
            e.token.clone(),
            e.herkunft.dateiname.clone(),
            e.vorschau.clone(),
        )),
        Eintrag::Ergebnis { .. } => None,
    }) {
        Ok(g) => g.flatten(),
        Err(r) => return r,
    };
    let Some((token, dateiname, v)) = gezeigt else {
        return zurueck(
            &z,
            &a,
            "Keine Vorschau vorhanden (oder abgelaufen). Bitte die Datei hochladen.",
        )
        .await;
    };
    let ansicht = oder_500!(ansicht(&z, &v.plan));
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_meldungen()
        .zeigen(|r| {
            VorschauT {
                r,
                token,
                dateiname,
                v: ansicht,
                doppelte: v.doppelte_begriffe,
            }
            .render()
        })
        .await
}

/// Zurück zum Formular mit einer Meldung.
async fn zurueck<B: Bestaende, U: Umwelt>(
    z: &Zustand<B, U>,
    a: &Angemeldet,
    text: &str,
) -> Response {
    let mut d = Sitzungsdaten::von(a);
    d.melden("warning", text);
    umleiten(z, a, &mut d, HOCHLADEN).await
}

async fn einspielen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let f = felder(&anfrage);
    let entfernen = f.wert("entfernen") == "ja";
    let konto = a.konto.benutzer.id;
    let eintrag = match z.entwuerfe.nehmen(konto) {
        Ok(e) => e,
        Err(r) => return r,
    };
    let entwurf = match eintrag {
        Some(Eintrag::Entwurf(e)) if !f.wert("token").is_empty() && e.token == f.wert("token") => e,
        andere => {
            // Ein fremdes oder altes Token verwirft den aktuellen Entwurf nicht.
            if let Some(e) = andere
                && let Err(r) = z.entwuerfe.ablegen(konto, e)
            {
                return r;
            }
            return zurueck(
                &z,
                &a,
                "Die Vorschau ist nicht mehr aktuell. Bitte die Datei erneut hochladen.",
            )
            .await;
        }
    };
    if entfernen && f.wert("bestaetigt") != "on" {
        if let Err(r) = z.entwuerfe.ablegen(konto, Eintrag::Entwurf(entwurf)) {
            return r;
        }
        let mut d = Sitzungsdaten::von(&a);
        d.melden(
            "danger",
            "Zum Entfernen bitte bestätigen, dass Lernstand und Antworten dieser Karten verloren gehen.",
        );
        return umleiten(&z, &a, &mut d, VORSCHAU).await;
    }
    let ausgang = oder_500!(z.anwendung.einspielen(
        &entwurf.inhalt,
        &entwurf.herkunft,
        &entwurf.vorschau.plan,
        entfernen,
    ));
    let mut d = Sitzungsdaten::von(&a);
    match ausgang {
        Einspielausgang::Eingespielt { plan, buch } => {
            d.melden("success", plan.protokoll.nachricht.clone());
            if let Err(r) = z.entwuerfe.ablegen(
                konto,
                Eintrag::Ergebnis {
                    plan: Box::new(plan),
                    buch,
                },
            ) {
                return r;
            }
            umleiten(&z, &a, &mut d, ERGEBNIS).await
        }
        Einspielausgang::Veraltet(neu) => {
            let Some(token) = neues_token() else {
                return seiten::fehler_500(&Fehler("kein Zufall".into()));
            };
            let erneuert = Entwurf {
                token,
                vorschau: neu,
                ..*entwurf
            };
            if let Err(r) = z
                .entwuerfe
                .ablegen(konto, Eintrag::Entwurf(Box::new(erneuert)))
            {
                return r;
            }
            d.melden(
                "warning",
                "Der Bestand hat sich seit der Vorschau geändert; nichts wurde eingespielt. Bitte die neue Vorschau prüfen.",
            );
            umleiten(&z, &a, &mut d, VORSCHAU).await
        }
    }
}

#[derive(Template)]
#[template(path = "lerninhalt_ergebnis.html")]
struct ErgebnisT {
    r: Rahmen,
    buch_id: LehrwerkId,
    entfernt: usize,
    v: Planansicht,
}

async fn ergebnis<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let gezeigt = match z.entwuerfe.mit(a.konto.benutzer.id, |e| match e {
        Eintrag::Ergebnis { plan, buch } => Some(((**plan).clone(), *buch)),
        Eintrag::Entwurf(_) => None,
    }) {
        Ok(g) => g.flatten(),
        Err(r) => return r,
    };
    let Some((plan, buch_id)) = gezeigt else {
        return seiten::umleitung(HOCHLADEN);
    };
    let ansicht = oder_500!(ansicht(&z, &plan));
    let entfernt = if plan.entfernen {
        ansicht.z.karten_fehlend
    } else {
        0
    };
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_meldungen()
        .zeigen(|r| {
            ErgebnisT {
                r,
                buch_id,
                entfernt,
                v: ansicht,
            }
            .render()
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dateiname_ohne_pfad_und_nur_json() {
        assert_eq!(dateiname("gl1.json").as_deref(), Some("gl1.json"));
        assert_eq!(dateiname("../../etc/x.JSON").as_deref(), Some("x.JSON"));
        assert_eq!(dateiname("C:\\Users\\a\\b.json").as_deref(), Some("b.json"));
        assert_eq!(dateiname("a\u{0}\u{7}b.json").as_deref(), Some("ab.json"));
        assert_eq!(dateiname("x.csv"), None);
        assert_eq!(dateiname(".json"), None);
        assert_eq!(dateiname("ordner/"), None);
        let lang = format!("{}.json", "a".repeat(300));
        assert_eq!(dateiname(&lang), None);
    }
}
