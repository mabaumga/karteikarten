//! JSON-Upload (Port `Einspielen`, Paket 5f, KK-18, KK-40): Bestand eines Buchs lesen und einen
//! Plan in **einer** Transaktion (`BEGIN IMMEDIATE`, E3) ausführen. Jeder Verweis des Plans wird
//! geprüft (betroffene Zeilen); fehlt etwas, endet die Methode mit einem Fehler, die Transaktion
//! wird nicht bestätigt und SQLite rollt alles zurück. Doppelte Namen und Begriffe weisen die
//! eindeutigen Indizes des Django-Schemas ab (ebenfalls mit Rückrollen).
//!
//! Neue Zeilen bekommen Djangos Vorgaben (`thema`, `lehrbuch` leer, `fach = 1`, heute fällig); das
//! Protokoll (`ImportLog`) hat keinen Pfad und kein Archiv, weil die Datei nicht auf der Platte
//! liegt.

use std::collections::BTreeMap;

use karteikarten_domain::id::{EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId};
use karteikarten_domain::lerninhalt::Karteninhalt;
use karteikarten_domain::ports::{
    Bestandsblock, Bestandsbuch, Bestandskapitel, Bestandskarte, Bezug, Einspielen, Einspielplan,
    Ergebnis, Fehler, Offlinekarte, Zeitpunkt,
};
use sqlx::sqlite::SqliteQueryResult;

use crate::{Sqlite, django_zeit, fehler};

fn zahl(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

fn anzahl(n: i64) -> usize {
    usize::try_from(n).unwrap_or_default()
}

/// Genau eine Zeile betroffen, sonst gibt es das Ziel nicht (mehr).
fn genau_eine(r: SqliteQueryResult, was: &str) -> Ergebnis<()> {
    if r.rows_affected() == 1 {
        Ok(())
    } else {
        Err(Fehler(format!("Einspielen: {was} gibt es nicht")))
    }
}

struct Kartenfelder {
    begriff: String,
    definition: String,
    beispiele: String,
    beispiel_json: String,
    zusatz_label: String,
    zusatz_wert: String,
    zusatz_json: String,
    tags: String,
    seite: String,
}

impl From<&Karteninhalt> for Kartenfelder {
    fn from(k: &Karteninhalt) -> Self {
        Self {
            begriff: k.begriff.clone(),
            definition: k.definition.clone(),
            beispiele: k.beispiele.clone(),
            beispiel_json: k.beispiel_json.als_text(),
            zusatz_label: k.zusatz_label.clone(),
            zusatz_wert: k.zusatz_wert.clone(),
            zusatz_json: k.zusatz_json.als_text(),
            tags: k.tags.als_text(),
            seite: k.seite.clone(),
        }
    }
}

impl Einspielen for Sqlite {
    async fn einspielbestand(&self, name: &str, band: &str) -> Ergebnis<Option<Bestandsbuch>> {
        // Ein Lesezug für einen in sich stimmigen Stand.
        let mut tx = self.pool.begin().await.map_err(fehler)?;
        let Some(buch) = sqlx::query!(
            "SELECT id, verlag, sprachen, jahrgangsstufe_id FROM karteikarten_lehrwerk
             WHERE name = ? AND band = ? ORDER BY id LIMIT 1",
            name,
            band
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fehler)?
        else {
            return Ok(None);
        };
        let kapitel = sqlx::query!(
            "SELECT id, name FROM karteikarten_lehrwerkunit WHERE lehrwerk_id = ? ORDER BY id",
            buch.id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        let bloecke = sqlx::query!(
            r#"SELECT b.id, b.name, b.lehrwerk_unit_id AS "kapitel!"
               FROM karteikarten_lernblock b
               JOIN karteikarten_lehrwerkunit u ON u.id = b.lehrwerk_unit_id
               WHERE u.lehrwerk_id = ? ORDER BY b.name, b.id"#,
            buch.id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        let karten = sqlx::query!(
            r#"SELECT k.id, k.lernblock_id, k.begriff, k.definition, k.beispiele, k.beispiel_json,
                  k.zusatz_label, k.zusatz_wert, k.zusatz_json, k.tags, k.seite,
                  (SELECT COUNT(*) FROM karteikarten_benutzerkartestatus s WHERE s.karte_id = k.id)
                      AS "lernstaende!: i64",
                  (SELECT COUNT(*) FROM karteikarten_lernergebnis e WHERE e.karte_id = k.id)
                      AS "antworten!: i64"
               FROM karteikarten_karteikarte k
               JOIN karteikarten_lernblock b ON b.id = k.lernblock_id
               JOIN karteikarten_lehrwerkunit u ON u.id = b.lehrwerk_unit_id
               WHERE u.lehrwerk_id = ? ORDER BY k.begriff, k.id"#,
            buch.id
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;

        let mut je_block: BTreeMap<i64, Vec<Bestandskarte>> = BTreeMap::new();
        for z in karten {
            je_block
                .entry(z.lernblock_id)
                .or_default()
                .push(Bestandskarte {
                    felder: Offlinekarte {
                        id: KarteId::from_trusted(z.id),
                        lernblock: LernblockId::from_trusted(z.lernblock_id),
                        begriff: z.begriff,
                        definition: z.definition,
                        beispiele: z.beispiele,
                        beispiel_json: z.beispiel_json,
                        zusatz_label: z.zusatz_label,
                        zusatz_wert: z.zusatz_wert,
                        zusatz_json: z.zusatz_json,
                        tags: z.tags,
                        seite: z.seite,
                    },
                    lernstaende: anzahl(z.lernstaende),
                    antworten: anzahl(z.antworten),
                });
        }
        let kapitel = kapitel
            .into_iter()
            .map(|k| Bestandskapitel {
                id: EinheitId::from_trusted(k.id),
                name: k.name,
                bloecke: bloecke
                    .iter()
                    .filter(|b| b.kapitel == k.id)
                    .map(|b| Bestandsblock {
                        id: LernblockId::from_trusted(b.id),
                        name: b.name.clone(),
                        karten: je_block.remove(&b.id).unwrap_or_default(),
                    })
                    .collect(),
            })
            .collect();
        Ok(Some(Bestandsbuch {
            id: LehrwerkId::from_trusted(buch.id),
            verlag: buch.verlag,
            sprachen: buch.sprachen,
            jahrgangsstufe: buch.jahrgangsstufe_id.map(JahrgangsstufeId::from_trusted),
            kapitel,
        }))
    }

    async fn einspielen(&self, plan: &Einspielplan, jetzt: Zeitpunkt) -> Ergebnis<LehrwerkId> {
        let zeit = django_zeit(jetzt);
        let heute = jetzt.date();
        let p = &plan.buch;
        let mut tx = self.schreiben().await?;

        let schulfach = match &p.schulfach {
            Bezug::Vorhanden(id) => id.get(),
            Bezug::Neu(name) => sqlx::query_scalar!(
                r#"INSERT INTO karteikarten_schulfach (name, beschreibung) VALUES (?, '')
                   RETURNING id AS "id!""#,
                name
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(fehler)?,
        };
        let jahrgangsstufe = match &p.jahrgangsstufe {
            None => None,
            Some(Bezug::Vorhanden(id)) => Some(id.get()),
            Some(Bezug::Neu(stufe)) => Some(
                sqlx::query_scalar!(
                    r#"INSERT INTO karteikarten_jahrgangsstufe (stufe, bezeichnung) VALUES (?, '')
                       RETURNING id AS "id!""#,
                    stufe
                )
                .fetch_one(&mut *tx)
                .await
                .map_err(fehler)?,
            ),
        };
        let buch = match p.id {
            Some(id) => {
                let id = id.get();
                let r = sqlx::query!(
                    "UPDATE karteikarten_lehrwerk SET schulfach_id = ?, jahrgangsstufe_id = ?,
                     verlag = ?, sprachen = ? WHERE id = ?",
                    schulfach,
                    jahrgangsstufe,
                    p.verlag,
                    p.sprachen,
                    id
                )
                .execute(&mut *tx)
                .await
                .map_err(fehler)?;
                genau_eine(r, "das Buch")?;
                id
            }
            None => sqlx::query_scalar!(
                r#"INSERT INTO karteikarten_lehrwerk
                   (name, band, verlag, sprachen, erstellt_am, schulfach_id, jahrgangsstufe_id)
                   VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id AS "id!""#,
                p.name,
                p.band,
                p.verlag,
                p.sprachen,
                zeit,
                schulfach,
                jahrgangsstufe
            )
            .fetch_one(&mut *tx)
            .await
            .map_err(fehler)?,
        };

        for k in &plan.kapitel {
            let kapitel = match k.id {
                Some(id) => {
                    let id = id.get();
                    let r = sqlx::query!(
                        "UPDATE karteikarten_lehrwerkunit SET beschreibung = ?, reihenfolge = ?
                         WHERE id = ? AND lehrwerk_id = ?",
                        k.beschreibung,
                        k.reihenfolge,
                        id,
                        buch
                    )
                    .execute(&mut *tx)
                    .await
                    .map_err(fehler)?;
                    genau_eine(r, "das Kapitel")?;
                    id
                }
                None => sqlx::query_scalar!(
                    r#"INSERT INTO karteikarten_lehrwerkunit
                       (name, beschreibung, reihenfolge, lehrwerk_id)
                       VALUES (?, ?, ?, ?) RETURNING id AS "id!""#,
                    k.name,
                    k.beschreibung,
                    k.reihenfolge,
                    buch
                )
                .fetch_one(&mut *tx)
                .await
                .map_err(fehler)?,
            };

            for b in &k.bloecke {
                let block = match b.id {
                    Some(id) => {
                        let id = id.get();
                        let r = sqlx::query!(
                            "UPDATE karteikarten_lernblock SET beschreibung = ?, bidirektional = ?,
                             feld_konfiguration = ?, import_quelle = ?, import_hash = ?,
                             aktualisiert_am = ? WHERE id = ? AND lehrwerk_unit_id = ?",
                            b.beschreibung,
                            b.bidirektional,
                            b.feld_konfiguration,
                            plan.protokoll.dateiname,
                            plan.protokoll.datei_hash,
                            zeit,
                            id,
                            kapitel
                        )
                        .execute(&mut *tx)
                        .await
                        .map_err(fehler)?;
                        genau_eine(r, "der Block")?;
                        id
                    }
                    None => sqlx::query_scalar!(
                        r#"INSERT INTO karteikarten_lernblock
                           (name, beschreibung, thema, lehrbuch, bidirektional, feld_konfiguration,
                            import_hash, import_quelle, lehrwerk_unit_id, schulfach_id,
                            jahrgangsstufe_id, erstellt_am, aktualisiert_am)
                           VALUES (?, ?, '', '', ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id AS "id!""#,
                        b.name,
                        b.beschreibung,
                        b.bidirektional,
                        b.feld_konfiguration,
                        plan.protokoll.datei_hash,
                        plan.protokoll.dateiname,
                        kapitel,
                        schulfach,
                        jahrgangsstufe,
                        zeit,
                        zeit
                    )
                    .fetch_one(&mut *tx)
                    .await
                    .map_err(fehler)?,
                };

                for (id, inhalt) in &b.aendern {
                    let (id, f) = (id.get(), Kartenfelder::from(inhalt));
                    let r = sqlx::query!(
                        "UPDATE karteikarten_karteikarte SET definition = ?, beispiele = ?,
                         beispiel_json = ?, zusatz_label = ?, zusatz_wert = ?, zusatz_json = ?,
                         tags = ?, seite = ?, aktualisiert_am = ?
                         WHERE id = ? AND lernblock_id = ? AND begriff = ?",
                        f.definition,
                        f.beispiele,
                        f.beispiel_json,
                        f.zusatz_label,
                        f.zusatz_wert,
                        f.zusatz_json,
                        f.tags,
                        f.seite,
                        zeit,
                        id,
                        block,
                        f.begriff
                    )
                    .execute(&mut *tx)
                    .await
                    .map_err(fehler)?;
                    genau_eine(r, "die Karte")?;
                }
                for inhalt in &b.neu {
                    let f = Kartenfelder::from(inhalt);
                    sqlx::query!(
                        "INSERT INTO karteikarten_karteikarte
                         (lernblock_id, begriff, definition, beispiele, beispiel_json, zusatz_label,
                          zusatz_wert, zusatz_json, tags, seite, fach, naechste_wiederholung,
                          erstellt_am, aktualisiert_am)
                         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?)",
                        block,
                        f.begriff,
                        f.definition,
                        f.beispiele,
                        f.beispiel_json,
                        f.zusatz_label,
                        f.zusatz_wert,
                        f.zusatz_json,
                        f.tags,
                        f.seite,
                        heute,
                        zeit,
                        zeit
                    )
                    .execute(&mut *tx)
                    .await
                    .map_err(fehler)?;
                }
                if plan.entfernen {
                    for fehlt in &b.fehlend {
                        let id = fehlt.id.get();
                        let da = sqlx::query_scalar!(
                            r#"SELECT COUNT(*) AS "n!: i64" FROM karteikarten_karteikarte
                               WHERE id = ? AND lernblock_id = ?"#,
                            id,
                            block
                        )
                        .fetch_one(&mut *tx)
                        .await
                        .map_err(fehler)?;
                        if da != 1 {
                            return Err(Fehler(
                                "Einspielen: die Karte zum Entfernen gibt es nicht".into(),
                            ));
                        }
                        sqlx::query!(
                            "DELETE FROM karteikarten_benutzerkartestatus WHERE karte_id = ?",
                            id
                        )
                        .execute(&mut *tx)
                        .await
                        .map_err(fehler)?;
                        sqlx::query!(
                            "DELETE FROM karteikarten_lernergebnis WHERE karte_id = ?",
                            id
                        )
                        .execute(&mut *tx)
                        .await
                        .map_err(fehler)?;
                        sqlx::query!(
                            "DELETE FROM karteikarten_test_karten WHERE karteikarte_id = ?",
                            id
                        )
                        .execute(&mut *tx)
                        .await
                        .map_err(fehler)?;
                        sqlx::query!("DELETE FROM karteikarten_karteikarte WHERE id = ?", id)
                            .execute(&mut *tx)
                            .await
                            .map_err(fehler)?;
                    }
                }
            }
        }

        let pr = &plan.protokoll;
        let (karten, bloecke) = (zahl(pr.anzahl_karten), zahl(pr.anzahl_bloecke));
        sqlx::query!(
            "INSERT INTO karteikarten_importlog
             (dateiname, dateipfad, datei_hash, status, nachricht, anzahl_karten, anzahl_bloecke,
              importiert_am, archiv_pfad, lehrwerk_id)
             VALUES (?, '', ?, 'success', ?, ?, ?, ?, '', ?)",
            pr.dateiname,
            pr.datei_hash,
            pr.nachricht,
            karten,
            bloecke,
            zeit,
            buch
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;
        Ok(LehrwerkId::from_trusted(buch))
    }
}
