//! Verwaltung des Lernstoffs (Port `Pflege`, Welle 5): Blöcke, Karten, Bücher, Kapitel. Jede
//! Methode ist eine Transaktion (E3). Das Schema kaskadiert nicht (E4): Löschen nimmt die
//! abhängigen Zeilen ausdrücklich mit, wie Djangos `on_delete=CASCADE` bzw. `SET_NULL`. Neue Zeilen
//! bekommen Djangos Vorgaben (`default=dict`/`list`, `fach = 1`, heute fällig).

use karteikarten_domain::id::{
    BenutzerId, EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId,
};
use karteikarten_domain::lernstoff::{Einheit, Lehrwerk};
use karteikarten_domain::ports::{
    Blockdaten, Buch, Buchdaten, Ergebnis, Kapitel, Kapiteldaten, Kartendaten, Pflege, Zeitpunkt,
};

use crate::{Sqlite, django_zeit, fehler};

struct BuchZeile {
    id: i64,
    name: String,
    band: String,
    verlag: String,
    schulfach_id: Option<i64>,
    jahrgangsstufe_id: Option<i64>,
}

impl From<BuchZeile> for Buch {
    fn from(z: BuchZeile) -> Self {
        Buch {
            lehrwerk: Lehrwerk {
                id: LehrwerkId::from_trusted(z.id),
                name: z.name,
                band: z.band,
                schulfach: z.schulfach_id.map(SchulfachId::from_trusted),
                jahrgangsstufe: z.jahrgangsstufe_id.map(JahrgangsstufeId::from_trusted),
            },
            verlag: z.verlag,
        }
    }
}

struct KapitelZeile {
    id: i64,
    lehrwerk_id: i64,
    name: String,
    beschreibung: String,
    reihenfolge: i64,
}

impl From<KapitelZeile> for Kapitel {
    fn from(z: KapitelZeile) -> Self {
        Kapitel {
            einheit: Einheit {
                id: EinheitId::from_trusted(z.id),
                lehrwerk: LehrwerkId::from_trusted(z.lehrwerk_id),
                name: z.name,
                reihenfolge: z.reihenfolge,
            },
            beschreibung: z.beschreibung,
        }
    }
}

impl Pflege for Sqlite {
    async fn buecher(&self) -> Ergebnis<Vec<Buch>> {
        let zeilen = sqlx::query_as!(
            BuchZeile,
            "SELECT id, name, band, verlag, schulfach_id, jahrgangsstufe_id
             FROM karteikarten_lehrwerk ORDER BY name, band, id"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(Buch::from).collect())
    }

    async fn kapitel_des_buchs(&self, buch: LehrwerkId) -> Ergebnis<Vec<Kapitel>> {
        let id = buch.get();
        let zeilen = sqlx::query_as!(
            KapitelZeile,
            "SELECT id, lehrwerk_id, name, beschreibung, reihenfolge FROM karteikarten_lehrwerkunit
             WHERE lehrwerk_id = ? ORDER BY reihenfolge, name, id",
            id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(Kapitel::from).collect())
    }

    async fn kapitel(&self, id: EinheitId) -> Ergebnis<Option<Kapitel>> {
        let id = id.get();
        let zeile = sqlx::query_as!(
            KapitelZeile,
            "SELECT id, lehrwerk_id, name, beschreibung, reihenfolge FROM karteikarten_lehrwerkunit
             WHERE id = ?",
            id
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(Kapitel::from))
    }

    async fn block_anlegen(
        &self,
        d: &Blockdaten,
        benutzer: BenutzerId,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<LernblockId> {
        let zeit = django_zeit(jetzt);
        let einheit = d.einheit.map(EinheitId::get);
        let konto = benutzer.get();
        let mut tx = self.schreiben().await?;
        let id = sqlx::query_scalar!(
            r#"INSERT INTO karteikarten_lernblock
               (name, beschreibung, thema, lehrbuch, bidirektional, feld_konfiguration,
                import_hash, import_quelle, lehrwerk_unit_id, erstellt_am, aktualisiert_am)
               VALUES (?, ?, '', ?, ?, '{}', '', '', ?, ?, ?) RETURNING id AS "id!""#,
            d.name,
            d.beschreibung,
            d.lehrbuch,
            d.bidirektional,
            einheit,
            zeit,
            zeit
        )
        .fetch_one(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "INSERT INTO karteikarten_benutzerlernblock (benutzer_id, lernblock_id, hinzugefuegt_am)
             VALUES (?, ?, ?)",
            konto,
            id,
            zeit
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;
        Ok(LernblockId::from_trusted(id))
    }

    async fn block_aendern(
        &self,
        id: LernblockId,
        d: &Blockdaten,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<()> {
        let (id, zeit, einheit) = (id.get(), django_zeit(jetzt), d.einheit.map(EinheitId::get));
        sqlx::query!(
            "UPDATE karteikarten_lernblock SET name = ?, beschreibung = ?, lehrbuch = ?,
             bidirektional = ?, lehrwerk_unit_id = ?, aktualisiert_am = ? WHERE id = ?",
            d.name,
            d.beschreibung,
            d.lehrbuch,
            d.bidirektional,
            einheit,
            zeit,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(())
    }

    async fn block_loeschen(&self, id: LernblockId) -> Ergebnis<()> {
        let id = id.get();
        let mut tx = self.schreiben().await?;
        sqlx::query!(
            "DELETE FROM karteikarten_benutzerkartestatus WHERE karte_id IN (SELECT id FROM karteikarten_karteikarte WHERE lernblock_id = ?)",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_lernergebnis WHERE karte_id IN (SELECT id FROM karteikarten_karteikarte WHERE lernblock_id = ?)",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_test_karten WHERE karteikarte_id IN (SELECT id FROM karteikarten_karteikarte WHERE lernblock_id = ?)",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_karteikarte WHERE lernblock_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_benutzerlernblock WHERE lernblock_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_tagesstatistik WHERE lernblock_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!("DELETE FROM karteikarten_lernblock WHERE id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }

    async fn karte_anlegen(
        &self,
        block: LernblockId,
        d: &Kartendaten,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<KarteId> {
        let (block, zeit) = (block.get(), django_zeit(jetzt));
        let heute = jetzt.date();
        let id = sqlx::query_scalar!(
            r#"INSERT INTO karteikarten_karteikarte
               (lernblock_id, begriff, definition, beispiele, beispiel_json, zusatz_label,
                zusatz_wert, zusatz_json, tags, seite, fach, naechste_wiederholung, erstellt_am,
                aktualisiert_am)
               VALUES (?, ?, ?, ?, '{}', ?, ?, '{}', '[]', '', 1, ?, ?, ?) RETURNING id AS "id!""#,
            block,
            d.begriff,
            d.definition,
            d.beispiele,
            d.zusatz_label,
            d.zusatz_wert,
            heute,
            zeit,
            zeit
        )
        .fetch_one(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(KarteId::from_trusted(id))
    }

    async fn karte_aendern(&self, id: KarteId, d: &Kartendaten, jetzt: Zeitpunkt) -> Ergebnis<()> {
        let (id, zeit) = (id.get(), django_zeit(jetzt));
        sqlx::query!(
            "UPDATE karteikarten_karteikarte SET begriff = ?, definition = ?, beispiele = ?,
             zusatz_label = ?, zusatz_wert = ?, aktualisiert_am = ? WHERE id = ?",
            d.begriff,
            d.definition,
            d.beispiele,
            d.zusatz_label,
            d.zusatz_wert,
            zeit,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(())
    }

    async fn karte_loeschen(&self, id: KarteId) -> Ergebnis<()> {
        let id = id.get();
        let mut tx = self.schreiben().await?;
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
        tx.commit().await.map_err(fehler)
    }

    async fn buch_anlegen(&self, d: &Buchdaten, jetzt: Zeitpunkt) -> Ergebnis<LehrwerkId> {
        let zeit = django_zeit(jetzt);
        let (fach, stufe) = (
            d.schulfach.map(SchulfachId::get),
            d.jahrgangsstufe.map(JahrgangsstufeId::get),
        );
        let id = sqlx::query_scalar!(
            r#"INSERT INTO karteikarten_lehrwerk
               (name, band, verlag, sprachen, schulfach_id, jahrgangsstufe_id, erstellt_am)
               VALUES (?, ?, ?, '[]', ?, ?, ?) RETURNING id AS "id!""#,
            d.name,
            d.band,
            d.verlag,
            fach,
            stufe,
            zeit
        )
        .fetch_one(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(LehrwerkId::from_trusted(id))
    }

    async fn buch_aendern(&self, id: LehrwerkId, d: &Buchdaten) -> Ergebnis<()> {
        let (id, fach, stufe) = (
            id.get(),
            d.schulfach.map(SchulfachId::get),
            d.jahrgangsstufe.map(JahrgangsstufeId::get),
        );
        sqlx::query!(
            "UPDATE karteikarten_lehrwerk SET name = ?, band = ?, verlag = ?, schulfach_id = ?,
             jahrgangsstufe_id = ? WHERE id = ?",
            d.name,
            d.band,
            d.verlag,
            fach,
            stufe,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(())
    }

    async fn buch_loeschen(&self, id: LehrwerkId) -> Ergebnis<()> {
        let id = id.get();
        let mut tx = self.schreiben().await?;
        sqlx::query!(
            "UPDATE karteikarten_lernblock SET lehrwerk_unit_id = NULL WHERE lehrwerk_unit_id IN
             (SELECT id FROM karteikarten_lehrwerkunit WHERE lehrwerk_id = ?)",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "UPDATE karteikarten_importlog SET lehrwerk_id = NULL WHERE lehrwerk_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_lehrwerkunit WHERE lehrwerk_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!("DELETE FROM karteikarten_lehrwerk WHERE id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }

    async fn kapitel_anlegen(&self, buch: LehrwerkId, d: &Kapiteldaten) -> Ergebnis<EinheitId> {
        let buch = buch.get();
        let id = sqlx::query_scalar!(
            r#"INSERT INTO karteikarten_lehrwerkunit (lehrwerk_id, name, beschreibung, reihenfolge)
               VALUES (?, ?, ?, ?) RETURNING id AS "id!""#,
            buch,
            d.name,
            d.beschreibung,
            d.reihenfolge
        )
        .fetch_one(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(EinheitId::from_trusted(id))
    }

    async fn kapitel_aendern(&self, id: EinheitId, d: &Kapiteldaten) -> Ergebnis<()> {
        let id = id.get();
        sqlx::query!(
            "UPDATE karteikarten_lehrwerkunit SET name = ?, beschreibung = ?, reihenfolge = ?
             WHERE id = ?",
            d.name,
            d.beschreibung,
            d.reihenfolge,
            id
        )
        .execute(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(())
    }

    async fn kapitel_loeschen(&self, id: EinheitId) -> Ergebnis<()> {
        let id = id.get();
        let mut tx = self.schreiben().await?;
        sqlx::query!(
            "UPDATE karteikarten_lernblock SET lehrwerk_unit_id = NULL WHERE lehrwerk_unit_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!("DELETE FROM karteikarten_lehrwerkunit WHERE id = ?", id)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }
}
