//! Persönlicher Lernstand: Kartenstände, Antworten, Tages- und Gesamtstatistik, Blockwahl.

use std::collections::HashMap;

use chrono::NaiveDate;
use karteikarten_domain::id::JahrgangsstufeId;
use karteikarten_domain::id::{BenutzerId, KarteId, LernblockId};
use karteikarten_domain::leitner::{Kartenstand, Stufe};
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::ports::{
    Antwortbuchung, Benutzerstatistik, Ergebnis, Fehler, Lernergebnis, Lernstand, Tagesstatistik,
    Zeitpunkt,
};
use sqlx::SqliteConnection;

use crate::{Sqlite, django_zeit, fehler, jetzt, json_liste, karten_json};

fn stufe(wert: i64) -> Ergebnis<Stufe> {
    Stufe::parse(wert).ok_or_else(|| Fehler(format!("Stufe {wert} liegt außerhalb von 1 bis 5")))
}

/// Legt die Statistik eines Kontos an, falls sie fehlt (`get_or_create_for_user`).
pub(crate) async fn statistik_sichern(
    c: &mut SqliteConnection,
    benutzer: BenutzerId,
) -> Ergebnis<()> {
    let id = benutzer.get();
    sqlx::query!(
        // Nicht `INSERT OR IGNORE`: das verbraucht bei AUTOINCREMENT auch ohne neue Zeile eine
        // Nummer (Übernahme-Probe W6); so wird nur angelegt, wenn die Zeile fehlt.
        "INSERT INTO karteikarten_benutzerstatistik
            (letzter_lerntag, streak, gesamt_gelernt, gesamt_richtig, benutzer_id,
             bevorzugte_jahrgangsstufe_id, muss_passwort_aendern, bevorzugter_modus)
         SELECT NULL, 0, 0, 0, ?1, NULL, 0, 'klassisch'
         WHERE NOT EXISTS (SELECT 1 FROM karteikarten_benutzerstatistik WHERE benutzer_id = ?1)",
        id
    )
    .execute(c)
    .await
    .map_err(fehler)?;
    Ok(())
}

async fn stand_schreiben(c: &mut SqliteConnection, s: &Kartenstand) -> Ergebnis<()> {
    let fach = i64::from(s.stufe.get());
    let (benutzer, karte) = (s.benutzer.get(), s.karte.get());
    // Erst ändern, nur ohne Zeile anlegen: ein Upsert verbraucht bei AUTOINCREMENT eine Nummer
    // (wie bei der Tagesstatistik, Schreib-Probe W6).
    let geaendert = sqlx::query!(
        "UPDATE karteikarten_benutzerkartestatus SET fach = ?, naechste_wiederholung = ?
         WHERE benutzer_id = ? AND karte_id = ?",
        fach,
        s.naechste_wiederholung,
        benutzer,
        karte
    )
    .execute(&mut *c)
    .await
    .map_err(fehler)?
    .rows_affected();
    if geaendert == 0 {
        sqlx::query!(
            "INSERT INTO karteikarten_benutzerkartestatus
                (fach, naechste_wiederholung, benutzer_id, karte_id) VALUES (?, ?, ?, ?)",
            fach,
            s.naechste_wiederholung,
            benutzer,
            karte
        )
        .execute(c)
        .await
        .map_err(fehler)?;
    }
    Ok(())
}

async fn staende_lesen(
    c: &mut SqliteConnection,
    benutzer: BenutzerId,
    liste: &str,
) -> Ergebnis<Vec<Kartenstand>> {
    let id = benutzer.get();
    let zeilen = sqlx::query!(
        "SELECT karte_id, fach, naechste_wiederholung FROM karteikarten_benutzerkartestatus
         WHERE benutzer_id = ? AND karte_id IN (SELECT value FROM json_each(?))
         ORDER BY karte_id",
        id,
        liste
    )
    .fetch_all(c)
    .await
    .map_err(fehler)?;
    zeilen
        .into_iter()
        .map(|z| {
            Ok(Kartenstand {
                benutzer,
                karte: KarteId::from_trusted(z.karte_id),
                stufe: stufe(z.fach)?,
                naechste_wiederholung: z.naechste_wiederholung,
            })
        })
        .collect()
}

impl Lernstand for Sqlite {
    async fn kartenstaende_sichern(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
        heute: NaiveDate,
    ) -> Ergebnis<Vec<Kartenstand>> {
        let liste = karten_json(karten);
        let id = benutzer.get();
        let mut tx = self.schreiben().await?;
        let fehlend = sqlx::query_scalar!(
            r#"SELECT COUNT(*) AS "n!: i64" FROM json_each(?) j
               WHERE NOT EXISTS (SELECT 1 FROM karteikarten_karteikarte k WHERE k.id = j.value)"#,
            liste
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fehler)?;
        if fehlend > 0 {
            return Err(Fehler(format!("{fehlend} der Karten gibt es nicht")));
        }
        sqlx::query!(
            "INSERT INTO karteikarten_benutzerkartestatus
                (fach, naechste_wiederholung, benutzer_id, karte_id)
             SELECT 1, ?1, ?2, j.value FROM json_each(?3) j
             WHERE NOT EXISTS (SELECT 1 FROM karteikarten_benutzerkartestatus s
                               WHERE s.benutzer_id = ?2 AND s.karte_id = j.value)",
            heute,
            id,
            liste
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        let staende = staende_lesen(&mut tx, benutzer, &liste).await?;
        tx.commit().await.map_err(fehler)?;
        let nach_karte: HashMap<KarteId, Kartenstand> =
            staende.into_iter().map(|s| (s.karte, s)).collect();
        karten
            .iter()
            .map(|k| {
                nach_karte
                    .get(k)
                    .cloned()
                    .ok_or_else(|| Fehler(format!("Stand zu Karte {k} fehlt")))
            })
            .collect()
    }

    async fn kartenstaende(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
    ) -> Ergebnis<Vec<Kartenstand>> {
        let mut c = self.pool.acquire().await.map_err(fehler)?;
        staende_lesen(&mut c, benutzer, &karten_json(karten)).await
    }

    async fn kartenstaende_speichern(&self, staende: &[Kartenstand]) -> Ergebnis<()> {
        let mut tx = self.schreiben().await?;
        for s in staende {
            stand_schreiben(&mut tx, s).await?;
        }
        tx.commit().await.map_err(fehler)
    }

    async fn antwort_buchen(&self, b: &Antwortbuchung) -> Ergebnis<()> {
        let benutzer = b.benutzer.get();
        let karte = b.ergebnis.karte.get();
        let block = b.lernblock.get();
        let zeit = django_zeit(b.ergebnis.zeitstempel);
        let (richtig, falsch) = if b.ergebnis.richtig {
            (1_i64, 0_i64)
        } else {
            (0, 1)
        };
        let mut tx = self.schreiben().await?;
        stand_schreiben(&mut tx, &b.stand).await?;
        sqlx::query!(
            "INSERT INTO karteikarten_lernergebnis (modus, richtig, zeitstempel, karte_id, benutzer_id)
             VALUES (?, ?, ?, ?, ?)",
            b.ergebnis.modus,
            b.ergebnis.richtig,
            zeit,
            karte,
            benutzer
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        // Erst ändern, nur ohne Zeile anlegen (Djangos `get_or_create` + `save`). Ein Upsert
        // (`ON CONFLICT DO UPDATE`) verbraucht bei AUTOINCREMENT trotzdem eine Nummer, die Ids
        // liefen dann der Django-Fassung davon (Schreib-Probe W6).
        let geaendert = sqlx::query!(
            "UPDATE karteikarten_tagesstatistik
             SET gelernt = gelernt + 1, richtig = richtig + ?, falsch = falsch + ?
             WHERE benutzer_id = ? AND lernblock_id = ? AND datum = ?",
            richtig,
            falsch,
            benutzer,
            block,
            b.heute
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .rows_affected();
        if geaendert == 0 {
            sqlx::query!(
                "INSERT INTO karteikarten_tagesstatistik
                    (datum, gelernt, richtig, falsch, lernblock_id, benutzer_id)
                 VALUES (?, 1, ?, ?, ?, ?)",
                b.heute,
                richtig,
                falsch,
                block,
                benutzer
            )
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        }
        statistik_sichern(&mut tx, b.benutzer).await?;
        sqlx::query!(
            "UPDATE karteikarten_benutzerstatistik
             SET gesamt_gelernt = gesamt_gelernt + 1, gesamt_richtig = gesamt_richtig + ?
             WHERE benutzer_id = ?",
            richtig,
            benutzer
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        if let Some((serie, tag)) = b.serie {
            sqlx::query!(
                "UPDATE karteikarten_benutzerstatistik SET streak = ?, letzter_lerntag = ?
                 WHERE benutzer_id = ?",
                serie,
                tag,
                benutzer
            )
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        }
        tx.commit().await.map_err(fehler)
    }

    async fn lernergebnisse(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
    ) -> Ergebnis<Vec<Lernergebnis>> {
        let id = benutzer.get();
        let liste = karten_json(karten);
        let zeilen = sqlx::query!(
            "SELECT karte_id, modus, richtig, zeitstempel FROM karteikarten_lernergebnis
             WHERE benutzer_id = ? AND karte_id IN (SELECT value FROM json_each(?))
             ORDER BY zeitstempel, id",
            id,
            liste
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Lernergebnis {
                karte: KarteId::from_trusted(z.karte_id),
                modus: z.modus,
                richtig: z.richtig,
                zeitstempel: z.zeitstempel,
            })
            .collect())
    }

    async fn lernergebnisse_zwischen(
        &self,
        benutzer: BenutzerId,
        von: Zeitpunkt,
        bis: Zeitpunkt,
        bloecke: Option<&[LernblockId]>,
    ) -> Ergebnis<Vec<Lernergebnis>> {
        let id = benutzer.get();
        let (von, bis) = (django_zeit(von), django_zeit(bis));
        let filter = bloecke.map(|b| json_liste(b.iter().map(|l| l.get())));
        let zeilen = sqlx::query!(
            "SELECT l.karte_id, l.modus, l.richtig, l.zeitstempel
             FROM karteikarten_lernergebnis l
             JOIN karteikarten_karteikarte k ON k.id = l.karte_id
             WHERE l.benutzer_id = ?1 AND l.zeitstempel >= ?2 AND l.zeitstempel < ?3
               AND (?4 IS NULL OR k.lernblock_id IN (SELECT value FROM json_each(?4)))
             ORDER BY l.zeitstempel, l.id",
            id,
            von,
            bis,
            filter
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Lernergebnis {
                karte: KarteId::from_trusted(z.karte_id),
                modus: z.modus,
                richtig: z.richtig,
                zeitstempel: z.zeitstempel,
            })
            .collect())
    }

    async fn tagesstatistiken(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        ab: NaiveDate,
    ) -> Ergebnis<Vec<Tagesstatistik>> {
        let (id, lb) = (benutzer.get(), block.get());
        let zeilen = sqlx::query!(
            "SELECT lernblock_id, datum, gelernt, richtig, falsch FROM karteikarten_tagesstatistik
             WHERE benutzer_id = ? AND lernblock_id = ? AND datum >= ? ORDER BY datum, id",
            id,
            lb,
            ab
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Tagesstatistik {
                lernblock: LernblockId::from_trusted(z.lernblock_id),
                datum: z.datum,
                gelernt: z.gelernt,
                richtig: z.richtig,
                falsch: z.falsch,
            })
            .collect())
    }

    async fn benutzerstatistik(&self, benutzer: BenutzerId) -> Ergebnis<Benutzerstatistik> {
        let id = benutzer.get();
        let mut tx = self.schreiben().await?;
        statistik_sichern(&mut tx, benutzer).await?;
        let z = sqlx::query!(
            "SELECT bevorzugte_jahrgangsstufe_id, bevorzugter_modus, muss_passwort_aendern,
                    letzter_lerntag, streak, gesamt_gelernt, gesamt_richtig
             FROM karteikarten_benutzerstatistik WHERE benutzer_id = ?",
            id
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;
        Ok(Benutzerstatistik {
            bevorzugte_jahrgangsstufe: z
                .bevorzugte_jahrgangsstufe_id
                .map(JahrgangsstufeId::from_trusted),
            bevorzugter_modus: z.bevorzugter_modus,
            muss_passwort_aendern: z.muss_passwort_aendern,
            letzter_lerntag: z.letzter_lerntag,
            streak: z.streak,
            gesamt_gelernt: z.gesamt_gelernt,
            gesamt_richtig: z.gesamt_richtig,
        })
    }

    async fn bevorzugten_modus_setzen(
        &self,
        benutzer: BenutzerId,
        modus: Lernmodus,
    ) -> Ergebnis<()> {
        let id = benutzer.get();
        let schluessel = modus.schluessel();
        let mut tx = self.schreiben().await?;
        statistik_sichern(&mut tx, benutzer).await?;
        sqlx::query!(
            "UPDATE karteikarten_benutzerstatistik SET bevorzugter_modus = ? WHERE benutzer_id = ?",
            schluessel,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }

    async fn gewaehlte_bloecke(&self, benutzer: BenutzerId) -> Ergebnis<Vec<LernblockId>> {
        let id = benutzer.get();
        let zeilen = sqlx::query_scalar!(
            "SELECT lernblock_id FROM karteikarten_benutzerlernblock WHERE benutzer_id = ?
             ORDER BY hinzugefuegt_am, id",
            id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(LernblockId::from_trusted).collect())
    }

    async fn blockwahl_aendern(
        &self,
        benutzer: BenutzerId,
        dazu: &[LernblockId],
        weg: &[LernblockId],
    ) -> Ergebnis<()> {
        let id = benutzer.get();
        let weg = json_liste(weg.iter().map(|b| b.get()));
        let zeit = django_zeit(jetzt());
        let mut tx = self.schreiben().await?;
        sqlx::query!(
            "DELETE FROM karteikarten_benutzerlernblock
             WHERE benutzer_id = ? AND lernblock_id IN (SELECT value FROM json_each(?))",
            id,
            weg
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        // Reihenfolge der Wahl bleibt die der Eingabe: eine Zeile je Block, unbekannte übergangen
        // (widersprueche.md Nr. 3).
        let mut gesehen = Vec::with_capacity(dazu.len());
        for block in dazu {
            if gesehen.contains(block) {
                continue;
            }
            gesehen.push(*block);
            let lb = block.get();
            sqlx::query!(
                "INSERT INTO karteikarten_benutzerlernblock (hinzugefuegt_am, benutzer_id, lernblock_id)
                 SELECT ?1, ?2, ?3
                 WHERE EXISTS (SELECT 1 FROM karteikarten_lernblock WHERE id = ?3)
                   AND NOT EXISTS (SELECT 1 FROM karteikarten_benutzerlernblock
                                   WHERE benutzer_id = ?2 AND lernblock_id = ?3)",
                zeit,
                id,
                lb
            )
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        }
        tx.commit().await.map_err(fehler)
    }
}
