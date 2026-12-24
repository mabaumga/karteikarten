//! Konten (`auth_user`), Profil und Zugang: Anmeldung, Sitzungen in `rs_sitzung`, Kennwort.

use karteikarten_domain::id::{BenutzerId, JahrgangsstufeId};
use karteikarten_domain::ports::{
    Anmeldekonto, Benutzer, Ergebnis, Fehler, Konten, Sitzungskonto, Zeitpunkt, Zugang,
};

use crate::lernstand::statistik_sichern;
use crate::{Sqlite, django_zeit, fehler};

impl Konten for Sqlite {
    async fn benutzer(&self, id: BenutzerId) -> Ergebnis<Option<Benutzer>> {
        let nummer = id.get();
        let zeile = sqlx::query!(
            "SELECT id, username, first_name, last_name, is_staff FROM auth_user WHERE id = ?",
            nummer
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(|z| Benutzer {
            id: BenutzerId::from_trusted(z.id),
            benutzername: z.username,
            vorname: z.first_name,
            nachname: z.last_name,
            ist_mitarbeiter: z.is_staff,
        }))
    }

    async fn profil_speichern(
        &self,
        benutzer: BenutzerId,
        vorname: &str,
        nachname: &str,
        jahrgangsstufe: Option<JahrgangsstufeId>,
    ) -> Ergebnis<()> {
        let id = benutzer.get();
        let stufe = jahrgangsstufe.map(JahrgangsstufeId::get);
        let mut tx = self.schreiben().await?;
        let geaendert = sqlx::query!(
            "UPDATE auth_user SET first_name = ?, last_name = ? WHERE id = ?",
            vorname,
            nachname,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .rows_affected();
        if geaendert == 0 {
            return Err(Fehler(format!("Konto {benutzer} gibt es nicht")));
        }
        statistik_sichern(&mut tx, benutzer).await?;
        sqlx::query!(
            "UPDATE karteikarten_benutzerstatistik SET bevorzugte_jahrgangsstufe_id = ?
             WHERE benutzer_id = ?",
            stufe,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }
}

impl Zugang for Sqlite {
    async fn anmeldekonto(&self, benutzername: &str) -> Ergebnis<Option<Anmeldekonto>> {
        let zeile = sqlx::query!(
            "SELECT id, password, is_active FROM auth_user WHERE username = ?",
            benutzername
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(|z| Anmeldekonto {
            id: BenutzerId::from_trusted(z.id),
            kennwort_hash: z.password,
            aktiv: z.is_active,
        }))
    }

    async fn sitzung_eroeffnen(
        &self,
        benutzer: BenutzerId,
        token_hash: &str,
        ablauf: Zeitpunkt,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<()> {
        let id = benutzer.get();
        let (ablauf, jetzt) = (django_zeit(ablauf), django_zeit(jetzt));
        let mut tx = self.schreiben().await?;
        // Abgelaufene Sitzungen räumt jede neue Anmeldung mit ab (kein eigener Pflegelauf).
        sqlx::query!("DELETE FROM rs_sitzung WHERE ablauf <= ?", jetzt)
            .execute(&mut *tx)
            .await
            .map_err(fehler)?;
        sqlx::query!(
            "INSERT INTO rs_sitzung (token_hash, benutzer_id, ablauf) VALUES (?, ?, ?)",
            token_hash,
            id,
            ablauf
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "UPDATE auth_user SET last_login = ? WHERE id = ?",
            jetzt,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }

    async fn sitzungskonto(
        &self,
        token_hash: &str,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<Option<Sitzungskonto>> {
        let jetzt = django_zeit(jetzt);
        let zeile = sqlx::query!(
            r#"SELECT u.id, u.username, u.first_name, u.last_name, u.is_staff,
                      COALESCE(st.muss_passwort_aendern, 0) AS "muss!: bool", s.daten
               FROM rs_sitzung s
               JOIN auth_user u ON u.id = s.benutzer_id
               LEFT JOIN karteikarten_benutzerstatistik st ON st.benutzer_id = u.id
               WHERE s.token_hash = ? AND s.ablauf > ? AND u.is_active"#,
            token_hash,
            jetzt
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(|z| Sitzungskonto {
            benutzer: Benutzer {
                id: BenutzerId::from_trusted(z.id),
                benutzername: z.username,
                vorname: z.first_name,
                nachname: z.last_name,
                ist_mitarbeiter: z.is_staff,
            },
            muss_passwort_aendern: z.muss,
            daten: z.daten,
        }))
    }

    async fn sitzungsdaten_setzen(&self, token_hash: &str, daten: &str) -> Ergebnis<()> {
        sqlx::query!(
            "UPDATE rs_sitzung SET daten = ? WHERE token_hash = ?",
            daten,
            token_hash
        )
        .execute(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(())
    }

    async fn sitzung_beenden(&self, token_hash: &str) -> Ergebnis<()> {
        sqlx::query!("DELETE FROM rs_sitzung WHERE token_hash = ?", token_hash)
            .execute(&self.pool)
            .await
            .map_err(fehler)?;
        Ok(())
    }

    async fn kennwort_hash(&self, benutzer: BenutzerId) -> Ergebnis<Option<String>> {
        let id = benutzer.get();
        sqlx::query_scalar!("SELECT password FROM auth_user WHERE id = ?", id)
            .fetch_optional(&self.pool)
            .await
            .map_err(fehler)
    }

    async fn kennwort_setzen(
        &self,
        benutzer: BenutzerId,
        kennwort_hash: &str,
        behalten: &str,
    ) -> Ergebnis<()> {
        let id = benutzer.get();
        let mut tx = self.schreiben().await?;
        let geaendert = sqlx::query!(
            "UPDATE auth_user SET password = ? WHERE id = ?",
            kennwort_hash,
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .rows_affected();
        if geaendert == 0 {
            return Err(Fehler(format!("Konto {benutzer} gibt es nicht")));
        }
        statistik_sichern(&mut tx, benutzer).await?;
        sqlx::query!(
            "UPDATE karteikarten_benutzerstatistik SET muss_passwort_aendern = 0
             WHERE benutzer_id = ?",
            id
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        sqlx::query!(
            "DELETE FROM rs_sitzung WHERE benutzer_id = ? AND token_hash <> ?",
            id,
            behalten
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?;
        tx.commit().await.map_err(fehler)
    }
}
