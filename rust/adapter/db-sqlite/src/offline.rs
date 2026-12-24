//! Offline-Abgleich: Blöcke und Karten mit allen Feldern der PWA (`sync_pull`, Welle 4).

use karteikarten_domain::id::{KarteId, LernblockId};
use karteikarten_domain::ports::{Ergebnis, Offline, Offlineblock, Offlinekarte};

use crate::{Sqlite, fehler, json_liste};

fn bloecke_json(ids: &[LernblockId]) -> String {
    json_liste(ids.iter().map(|b| b.get()))
}

impl Offline for Sqlite {
    async fn offline_bloecke(&self, ids: &[LernblockId]) -> Ergebnis<Vec<Offlineblock>> {
        let liste = bloecke_json(ids);
        let zeilen = sqlx::query!(
            "SELECT id, name, beschreibung, thema, bidirektional FROM karteikarten_lernblock
             WHERE id IN (SELECT value FROM json_each(?)) ORDER BY name, id",
            liste
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Offlineblock {
                id: LernblockId::from_trusted(z.id),
                name: z.name,
                beschreibung: z.beschreibung,
                thema: z.thema,
                bidirektional: z.bidirektional,
            })
            .collect())
    }

    async fn offline_karten(&self, bloecke: &[LernblockId]) -> Ergebnis<Vec<Offlinekarte>> {
        let liste = bloecke_json(bloecke);
        let zeilen = sqlx::query!(
            "SELECT id, lernblock_id, begriff, definition, beispiele, beispiel_json,
                zusatz_label, zusatz_wert, zusatz_json, tags, seite
             FROM karteikarten_karteikarte
             WHERE lernblock_id IN (SELECT value FROM json_each(?)) ORDER BY begriff, id",
            liste
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Offlinekarte {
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
            })
            .collect())
    }
}
