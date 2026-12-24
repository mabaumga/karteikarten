//! Übungssets („Tests“) eines Kontos. Jede Abfrage nennt das Konto: ein fremder Test ist
//! unsichtbar. Karten werden verwiesen (`karteikarten_test_karten`), in der Reihenfolge der
//! Aufnahme.

use std::collections::HashMap;

use karteikarten_domain::id::{BenutzerId, KarteId, TestId};
use karteikarten_domain::ports::{Benennung, Ergebnis, Fehler, Test, Uebungssets};
use sqlx::SqliteConnection;

use crate::{Sqlite, django_zeit, fehler, jetzt, karten_json};

async fn name_frei(
    c: &mut SqliteConnection,
    benutzer: i64,
    name: &str,
    ausser: i64,
) -> Ergebnis<bool> {
    let n = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "n!: i64" FROM karteikarten_test
           WHERE benutzer_id = ? AND name = ? AND id <> ?"#,
        benutzer,
        name,
        ausser
    )
    .fetch_one(c)
    .await
    .map_err(fehler)?;
    Ok(n == 0)
}

async fn neu(
    c: &mut SqliteConnection,
    benutzer: i64,
    name: &str,
    beschreibung: &str,
) -> Ergebnis<TestId> {
    let zeit = django_zeit(jetzt());
    let id = sqlx::query!(
        "INSERT INTO karteikarten_test (name, beschreibung, erstellt_am, aktualisiert_am, benutzer_id)
         VALUES (?, ?, ?, ?, ?)",
        name,
        beschreibung,
        zeit,
        zeit,
        benutzer
    )
    .execute(c)
    .await
    .map_err(fehler)?
    .last_insert_rowid();
    Ok(TestId::from_trusted(id))
}

async fn gehoert(c: &mut SqliteConnection, benutzer: i64, test: i64) -> Ergebnis<bool> {
    let n = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "n!: i64" FROM karteikarten_test WHERE id = ? AND benutzer_id = ?"#,
        test,
        benutzer
    )
    .fetch_one(c)
    .await
    .map_err(fehler)?;
    Ok(n > 0)
}

impl Uebungssets for Sqlite {
    async fn tests(&self, benutzer: BenutzerId) -> Ergebnis<Vec<Test>> {
        let id = benutzer.get();
        let zeilen = sqlx::query!(
            "SELECT id, name, beschreibung FROM karteikarten_test WHERE benutzer_id = ?
             ORDER BY name, id",
            id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        let karten = sqlx::query!(
            "SELECT tk.test_id, tk.karteikarte_id FROM karteikarten_test_karten tk
             JOIN karteikarten_test t ON t.id = tk.test_id
             WHERE t.benutzer_id = ? ORDER BY tk.id",
            id
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        let mut je_test: HashMap<i64, Vec<KarteId>> = HashMap::new();
        for k in karten {
            je_test
                .entry(k.test_id)
                .or_default()
                .push(KarteId::from_trusted(k.karteikarte_id));
        }
        Ok(zeilen
            .into_iter()
            .map(|z| Test {
                id: TestId::from_trusted(z.id),
                benutzer,
                karten: je_test.remove(&z.id).unwrap_or_default(),
                name: z.name,
                beschreibung: z.beschreibung,
            })
            .collect())
    }

    async fn test(&self, benutzer: BenutzerId, id: TestId) -> Ergebnis<Option<Test>> {
        let (b, t) = (benutzer.get(), id.get());
        let Some(z) = sqlx::query!(
            "SELECT id, name, beschreibung FROM karteikarten_test WHERE id = ? AND benutzer_id = ?",
            t,
            b
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?
        else {
            return Ok(None);
        };
        let karten = sqlx::query_scalar!(
            "SELECT karteikarte_id FROM karteikarten_test_karten WHERE test_id = ? ORDER BY id",
            t
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(Some(Test {
            id: TestId::from_trusted(z.id),
            benutzer,
            name: z.name,
            beschreibung: z.beschreibung,
            karten: karten.into_iter().map(KarteId::from_trusted).collect(),
        }))
    }

    async fn test_anlegen(
        &self,
        benutzer: BenutzerId,
        name: &str,
        beschreibung: &str,
    ) -> Ergebnis<Benennung> {
        let b = benutzer.get();
        let mut tx = self.schreiben().await?;
        if !name_frei(&mut tx, b, name, 0).await? {
            return Ok(Benennung::NameVergeben);
        }
        let id = neu(&mut tx, b, name, beschreibung).await?;
        tx.commit().await.map_err(fehler)?;
        Ok(Benennung::Gespeichert(id))
    }

    async fn test_mit_namen(&self, benutzer: BenutzerId, name: &str) -> Ergebnis<TestId> {
        let b = benutzer.get();
        let mut tx = self.schreiben().await?;
        let vorhanden = sqlx::query_scalar!(
            "SELECT id FROM karteikarten_test WHERE benutzer_id = ? AND name = ?",
            b,
            name
        )
        .fetch_optional(&mut *tx)
        .await
        .map_err(fehler)?;
        let id = match vorhanden {
            Some(id) => TestId::from_trusted(id),
            None => neu(&mut tx, b, name, "").await?,
        };
        tx.commit().await.map_err(fehler)?;
        Ok(id)
    }

    async fn test_aendern(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        name: &str,
        beschreibung: &str,
    ) -> Ergebnis<Benennung> {
        let (b, t) = (benutzer.get(), id.get());
        let zeit = django_zeit(jetzt());
        let mut tx = self.schreiben().await?;
        if !name_frei(&mut tx, b, name, t).await? {
            return Ok(Benennung::NameVergeben);
        }
        let geaendert = sqlx::query!(
            "UPDATE karteikarten_test SET name = ?, beschreibung = ?, aktualisiert_am = ?
             WHERE id = ? AND benutzer_id = ?",
            name,
            beschreibung,
            zeit,
            t,
            b
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .rows_affected();
        if geaendert == 0 {
            return Err(Fehler(format!("Test {id} gibt es für das Konto nicht")));
        }
        tx.commit().await.map_err(fehler)?;
        Ok(Benennung::Gespeichert(id))
    }

    async fn test_loeschen(&self, benutzer: BenutzerId, id: TestId) -> Ergebnis<()> {
        let (b, t) = (benutzer.get(), id.get());
        let mut tx = self.schreiben().await?;
        if gehoert(&mut tx, b, t).await? {
            // Django löscht die Zuordnungen selbst (kein ON DELETE CASCADE im Schema).
            sqlx::query!("DELETE FROM karteikarten_test_karten WHERE test_id = ?", t)
                .execute(&mut *tx)
                .await
                .map_err(fehler)?;
            sqlx::query!("DELETE FROM karteikarten_test WHERE id = ?", t)
                .execute(&mut *tx)
                .await
                .map_err(fehler)?;
        }
        tx.commit().await.map_err(fehler)
    }

    async fn karten_aufnehmen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        karten: &[KarteId],
    ) -> Ergebnis<usize> {
        let (b, t) = (benutzer.get(), id.get());
        let liste = karten_json(karten);
        let mut tx = self.schreiben().await?;
        if !gehoert(&mut tx, b, t).await? {
            return Err(Fehler(format!("Test {id} gibt es für das Konto nicht")));
        }
        let dazu = sqlx::query!(
            "INSERT INTO karteikarten_test_karten (test_id, karteikarte_id)
             SELECT ?1, j.value FROM json_each(?2) j
             WHERE EXISTS (SELECT 1 FROM karteikarten_karteikarte k WHERE k.id = j.value)
               AND NOT EXISTS (SELECT 1 FROM karteikarten_test_karten tk
                               WHERE tk.test_id = ?1 AND tk.karteikarte_id = j.value)",
            t,
            liste
        )
        .execute(&mut *tx)
        .await
        .map_err(fehler)?
        .rows_affected();
        tx.commit().await.map_err(fehler)?;
        usize::try_from(dazu).map_err(|e| Fehler(e.to_string()))
    }

    async fn karte_herausnehmen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        karte: KarteId,
    ) -> Ergebnis<()> {
        let (b, t, k) = (benutzer.get(), id.get(), karte.get());
        sqlx::query!(
            "DELETE FROM karteikarten_test_karten WHERE test_id = ?1 AND karteikarte_id = ?2
             AND EXISTS (SELECT 1 FROM karteikarten_test WHERE id = ?1 AND benutzer_id = ?3)",
            t,
            k,
            b
        )
        .execute(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(())
    }
}
