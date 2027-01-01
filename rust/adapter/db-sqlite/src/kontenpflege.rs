//! Benutzerverwaltung und Sicherung (Ports `Kontenpflege` und `Sicherung`, Paket 5e). Jede
//! schreibende Methode ist eine Transaktion (E3). Das Schema kaskadiert nicht (E4): Löschen eines
//! Kontos nimmt ausdrücklich mit, was Djangos `on_delete=CASCADE` mitnimmt, dazu `rs_sitzung`.

use std::collections::BTreeMap;

use karteikarten_domain::id::{BenutzerId, KarteId, LernblockId};
use karteikarten_domain::ports::{
    Benutzer, Ergebnis, Exportblock, Exportbuch, Exportkapitel, Kontenpflege, Konto,
    Kontoaenderung, Kontoanlage, Kontodaten, Offlinekarte, Sicherung, Zeitpunkt,
};

use crate::lernstand::statistik_sichern;
use crate::{Sqlite, django_zeit, fehler};

struct KontoZeile {
    id: i64,
    username: String,
    first_name: String,
    last_name: String,
    is_staff: bool,
    email: String,
    is_active: bool,
    muss: bool,
    streak: i64,
    gesamt_gelernt: i64,
    gesamt_richtig: i64,
    bloecke: i64,
}

impl From<KontoZeile> for Konto {
    fn from(z: KontoZeile) -> Self {
        Konto {
            benutzer: Benutzer {
                id: BenutzerId::from_trusted(z.id),
                benutzername: z.username,
                vorname: z.first_name,
                nachname: z.last_name,
                ist_mitarbeiter: z.is_staff,
            },
            email: z.email,
            aktiv: z.is_active,
            muss_passwort_aendern: z.muss,
            bloecke: usize::try_from(z.bloecke).unwrap_or(0),
            streak: z.streak,
            gesamt_gelernt: z.gesamt_gelernt,
            gesamt_richtig: z.gesamt_richtig,
        }
    }
}

impl Kontenpflege for Sqlite {
    async fn konten(&self) -> Ergebnis<Vec<Konto>> {
        let zeilen = sqlx::query_as!(
            KontoZeile,
            r#"SELECT u.id, u.username, u.first_name, u.last_name, u.is_staff, u.email,
                      u.is_active,
                      COALESCE(st.muss_passwort_aendern, 0) AS "muss!: bool",
                      COALESCE(st.streak, 0) AS "streak!: i64",
                      COALESCE(st.gesamt_gelernt, 0) AS "gesamt_gelernt!: i64",
                      COALESCE(st.gesamt_richtig, 0) AS "gesamt_richtig!: i64",
                      (SELECT COUNT(*) FROM karteikarten_benutzerlernblock l
                       WHERE l.benutzer_id = u.id) AS "bloecke!: i64"
               FROM auth_user u
               LEFT JOIN karteikarten_benutzerstatistik st ON st.benutzer_id = u.id
               ORDER BY u.username, u.id"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(Konto::from).collect())
    }

    async fn konto_mit_statistik(&self, id: BenutzerId) -> Ergebnis<Option<Konto>> {
        let nummer = id.get();
        let zeile = sqlx::query_as!(
            KontoZeile,
            r#"SELECT u.id, u.username, u.first_name, u.last_name, u.is_staff, u.email,
                      u.is_active,
                      COALESCE(st.muss_passwort_aendern, 0) AS "muss!: bool",
                      COALESCE(st.streak, 0) AS "streak!: i64",
                      COALESCE(st.gesamt_gelernt, 0) AS "gesamt_gelernt!: i64",
                      COALESCE(st.gesamt_richtig, 0) AS "gesamt_richtig!: i64",
                      (SELECT COUNT(*) FROM karteikarten_benutzerlernblock l
                       WHERE l.benutzer_id = u.id) AS "bloecke!: i64"
               FROM auth_user u
               LEFT JOIN karteikarten_benutzerstatistik st ON st.benutzer_id = u.id
               WHERE u.id = ?"#,
            nummer
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(Konto::from))
    }

    async fn benutzername_vergeben(&self, name: &str) -> Ergebnis<bool> {
        let da = sqlx::query_scalar!("SELECT id FROM auth_user WHERE username = ?", name)
            .fetch_optional(&self.pool)
            .await
            .map_err(fehler)?;
        Ok(da.is_some())
    }

    async fn konto_anlegen(&self, d: &Kontodaten, jetzt: Zeitpunkt) -> Ergebnis<Kontoanlage> {
        let beigetreten = django_zeit(jetzt);
        let mut tx = self.schreiben().await?;
        let da = sqlx::query_scalar!(
            "SELECT id FROM auth_user WHERE username = ?",
            d.benutzername
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fehler)?;
        if da.is_some() {
            return Ok(Kontoanlage::NameVergeben);
        }
        let id = sqlx::query!(
            "INSERT INTO auth_user (password, last_login, is_superuser, username, last_name,
                email, is_staff, is_active, date_joined, first_name)
             VALUES (?, NULL, 0, ?, ?, ?, ?, 1, ?, ?)",
            d.kennwort_hash,
            d.benutzername,
            d.nachname,
            d.email,
            d.mitarbeiter,
            beigetreten,
            d.vorname
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .last_insert_rowid();
        let benutzer = BenutzerId::from_trusted(id);
        statistik_sichern(&mut tx, benutzer).await?;
        sqlx::query!(
            "UPDATE karteikarten_benutzerstatistik SET muss_passwort_aendern = 1
             WHERE benutzer_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;
        Ok(Kontoanlage::Angelegt(benutzer))
    }

    async fn konto_aendern(&self, id: BenutzerId, a: &Kontoaenderung) -> Ergebnis<bool> {
        let nummer = id.get();
        let mut tx = self.schreiben().await?;
        let geaendert = sqlx::query!(
            "UPDATE auth_user SET first_name = ?, last_name = ?, email = ?, is_staff = ?,
                is_active = ? WHERE id = ?",
            a.vorname,
            a.nachname,
            a.email,
            a.mitarbeiter,
            a.aktiv,
            nummer
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .rows_affected();
        if geaendert == 0 {
            return Ok(false);
        }
        if let Some(hash) = &a.kennwort_hash {
            sqlx::query!(
                "UPDATE auth_user SET password = ? WHERE id = ?",
                hash,
                nummer
            )
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
            statistik_sichern(&mut tx, id).await?;
            sqlx::query!(
                "UPDATE karteikarten_benutzerstatistik SET muss_passwort_aendern = 1
                 WHERE benutzer_id = ?",
                nummer
            )
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
            // Django entwertet die Sitzungen über den geänderten Hash; hier enden sie ausdrücklich.
            sqlx::query!("DELETE FROM rs_sitzung WHERE benutzer_id = ?", nummer)
                .execute(&mut *tx)
                .await
                .map_err(fehler)?;
        }
        tx.commit().await.map_err(fehler)?;
        Ok(true)
    }

    async fn konto_loeschen(&self, id: BenutzerId) -> Ergebnis<bool> {
        let n = id.get();
        let mut tx = self.schreiben().await?;
        let da = sqlx::query_scalar!("SELECT id FROM auth_user WHERE id = ?", n)
            .fetch_optional(&mut *tx)
            .await
            .map_err(fehler)?;
        if da.is_none() {
            return Ok(false);
        }
        sqlx::query!("DELETE FROM rs_sitzung WHERE benutzer_id = ?", n)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_test_karten
             WHERE test_id IN (SELECT id FROM karteikarten_test WHERE benutzer_id = ?)",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!("DELETE FROM karteikarten_test WHERE benutzer_id = ?", n)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        sqlx::query!("DELETE FROM auth_user_groups WHERE user_id = ?", n)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM auth_user_user_permissions WHERE user_id = ?",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!("DELETE FROM django_admin_log WHERE user_id = ?", n)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_benutzerkartestatus WHERE benutzer_id = ?",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_benutzerlernblock WHERE benutzer_id = ?",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_benutzerstatistik WHERE benutzer_id = ?",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_lernergebnis WHERE benutzer_id = ?",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM karteikarten_tagesstatistik WHERE benutzer_id = ?",
            n
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!("DELETE FROM auth_user WHERE id = ?", n)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;
        Ok(true)
    }
}

impl Sicherung for Sqlite {
    async fn sicherungsinhalt(&self) -> Ergebnis<Vec<Exportbuch>> {
        let mut tx = self.pool.begin().await.map_err(fehler)?;
        let buecher = sqlx::query!(
            "SELECT l.id, l.name, l.band, l.verlag, l.sprachen, f.name AS \"fach?\",
                    j.stufe AS \"stufe?\"
             FROM karteikarten_lehrwerk l
             LEFT JOIN karteikarten_schulfach f ON f.id = l.schulfach_id
             LEFT JOIN karteikarten_jahrgangsstufe j ON j.id = l.jahrgangsstufe_id
             ORDER BY l.name, l.band, l.id"
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        let einheiten = sqlx::query!(
            "SELECT id, lehrwerk_id, name, beschreibung FROM karteikarten_lehrwerkunit
             ORDER BY reihenfolge, name, id"
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        let bloecke = sqlx::query!(
            r#"SELECT id, lehrwerk_unit_id AS "einheit!", name, beschreibung, bidirektional,
                      feld_konfiguration
               FROM karteikarten_lernblock WHERE lehrwerk_unit_id IS NOT NULL
               ORDER BY name, id"#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        let karten = sqlx::query!(
            "SELECT k.id, k.lernblock_id, k.begriff, k.definition, k.beispiele, k.beispiel_json,
                    k.zusatz_label, k.zusatz_wert, k.zusatz_json, k.tags, k.seite
             FROM karteikarten_karteikarte k
             JOIN karteikarten_lernblock b ON b.id = k.lernblock_id
             WHERE b.lehrwerk_unit_id IS NOT NULL
             ORDER BY k.begriff, k.id"
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)?;

        let mut karten_je_block: BTreeMap<i64, Vec<Offlinekarte>> = BTreeMap::new();
        for z in karten {
            karten_je_block
                .entry(z.lernblock_id)
                .or_default()
                .push(Offlinekarte {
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
                });
        }
        let mut bloecke_je_einheit: BTreeMap<i64, Vec<Exportblock>> = BTreeMap::new();
        for z in bloecke {
            bloecke_je_einheit
                .entry(z.einheit)
                .or_default()
                .push(Exportblock {
                    name: z.name,
                    beschreibung: z.beschreibung,
                    bidirektional: z.bidirektional,
                    feld_konfiguration: z.feld_konfiguration,
                    karten: karten_je_block.remove(&z.id).unwrap_or_default(),
                });
        }
        let mut kapitel_je_buch: BTreeMap<i64, Vec<Exportkapitel>> = BTreeMap::new();
        for z in einheiten {
            kapitel_je_buch
                .entry(z.lehrwerk_id)
                .or_default()
                .push(Exportkapitel {
                    name: z.name,
                    beschreibung: z.beschreibung,
                    bloecke: bloecke_je_einheit.remove(&z.id).unwrap_or_default(),
                });
        }
        Ok(buecher
            .into_iter()
            .map(|z| Exportbuch {
                kapitel: kapitel_je_buch.remove(&z.id).unwrap_or_default(),
                name: z.name,
                band: z.band,
                verlag: z.verlag,
                sprachen: z.sprachen,
                schulfach: z.fach,
                jahrgangsstufe: z.stufe,
            })
            .collect())
    }
}
