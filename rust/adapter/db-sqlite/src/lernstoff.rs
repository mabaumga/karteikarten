//! Lernstoff: Blöcke mit Einordnung, Karten, Schulfächer, Jahrgangsstufen, Lehrwerke, Einheiten.

use karteikarten_domain::id::{
    EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId,
};
use karteikarten_domain::lernstoff::{
    EingeordneterBlock, Einheit, Einordnung, Jahrgangsstufe, Karte, Lehrwerk, Lernblock, Schulfach,
};
use karteikarten_domain::ports::{Ergebnis, Lernstoff};

use crate::{Sqlite, fehler, karten_json};

/// Eine Zeile aus Block, Einheit, Lehrwerk und angezeigtem Schulfach (`display_schulfach`).
struct BlockZeile {
    id: i64,
    name: String,
    schulfach_id: Option<i64>,
    jahrgangsstufe_id: Option<i64>,
    lehrwerk_unit_id: Option<i64>,
    bidirektional: bool,
    feld_konfiguration: String,
    beschreibung: String,
    lehrbuch: String,
    u_id: Option<i64>,
    u_name: Option<String>,
    u_reihenfolge: Option<i64>,
    u_lehrwerk: Option<i64>,
    w_id: Option<i64>,
    w_name: Option<String>,
    w_band: Option<String>,
    w_schulfach: Option<i64>,
    w_stufe: Option<i64>,
    f_id: Option<i64>,
    f_name: Option<String>,
}

/// Ein Feld aus `feld_konfiguration` (JSON), wie `feld_konfiguration.get(...)`.
fn feld(konfiguration: &str, name: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(konfiguration)
        .ok()?
        .get(name)?
        .as_str()
        .map(str::to_string)
}

impl BlockZeile {
    fn einordnen(self) -> EingeordneterBlock {
        let einheit = match (self.u_id, self.u_lehrwerk) {
            (Some(id), Some(lehrwerk)) => Some(Einheit {
                id: EinheitId::from_trusted(id),
                lehrwerk: LehrwerkId::from_trusted(lehrwerk),
                name: self.u_name.unwrap_or_default(),
                reihenfolge: self.u_reihenfolge.unwrap_or_default(),
            }),
            _ => None,
        };
        let lehrwerk = self.w_id.map(|id| Lehrwerk {
            id: LehrwerkId::from_trusted(id),
            name: self.w_name.unwrap_or_default(),
            band: self.w_band.unwrap_or_default(),
            schulfach: self.w_schulfach.map(SchulfachId::from_trusted),
            jahrgangsstufe: self.w_stufe.map(JahrgangsstufeId::from_trusted),
        });
        let schulfach = self.f_id.map(|id| Schulfach {
            id: SchulfachId::from_trusted(id),
            name: self.f_name.unwrap_or_default(),
        });
        EingeordneterBlock {
            block: Lernblock {
                id: LernblockId::from_trusted(self.id),
                vorderseite: feld(&self.feld_konfiguration, "vorderseite"),
                rueckseite: feld(&self.feld_konfiguration, "rueckseite"),
                name: self.name,
                schulfach: self.schulfach_id.map(SchulfachId::from_trusted),
                jahrgangsstufe: self.jahrgangsstufe_id.map(JahrgangsstufeId::from_trusted),
                einheit: self.lehrwerk_unit_id.map(EinheitId::from_trusted),
                bidirektional: self.bidirektional,
                beschreibung: self.beschreibung,
                lehrbuch: self.lehrbuch,
            },
            einordnung: Einordnung {
                einheit,
                lehrwerk,
                schulfach,
            },
        }
    }
}

struct KartenZeile {
    id: i64,
    lernblock_id: i64,
    begriff: String,
    definition: String,
    beispiele: String,
    zusatz_label: String,
    zusatz_wert: String,
}

impl From<KartenZeile> for Karte {
    fn from(z: KartenZeile) -> Self {
        Karte {
            id: KarteId::from_trusted(z.id),
            lernblock: LernblockId::from_trusted(z.lernblock_id),
            begriff: z.begriff,
            definition: z.definition,
            beispiele: z.beispiele,
            zusatz_label: z.zusatz_label,
            zusatz_wert: z.zusatz_wert,
        }
    }
}

impl Lernstoff for Sqlite {
    async fn lernblock(&self, id: LernblockId) -> Ergebnis<Option<EingeordneterBlock>> {
        let zeile = sqlx::query_as!(
            BlockZeile,
            r#"SELECT b.id, b.name, b.schulfach_id, b.jahrgangsstufe_id, b.lehrwerk_unit_id,
                b.bidirektional, b.feld_konfiguration, b.beschreibung, b.lehrbuch,
                u.id AS "u_id?", u.name AS "u_name?", u.reihenfolge AS "u_reihenfolge?",
                u.lehrwerk_id AS "u_lehrwerk?",
                w.id AS "w_id?", w.name AS "w_name?", w.band AS "w_band?",
                w.schulfach_id AS "w_schulfach?", w.jahrgangsstufe_id AS "w_stufe?",
                f.id AS "f_id?", f.name AS "f_name?"
            FROM karteikarten_lernblock b
            LEFT JOIN karteikarten_lehrwerkunit u ON u.id = b.lehrwerk_unit_id
            LEFT JOIN karteikarten_lehrwerk w ON w.id = u.lehrwerk_id
            LEFT JOIN karteikarten_schulfach f ON f.id = COALESCE(w.schulfach_id, b.schulfach_id)
            WHERE b.id = ?"#,
            id.get()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(BlockZeile::einordnen))
    }

    async fn lernbloecke(&self) -> Ergebnis<Vec<EingeordneterBlock>> {
        let zeilen = sqlx::query_as!(
            BlockZeile,
            r#"SELECT b.id, b.name, b.schulfach_id, b.jahrgangsstufe_id, b.lehrwerk_unit_id,
                b.bidirektional, b.feld_konfiguration, b.beschreibung, b.lehrbuch,
                u.id AS "u_id?", u.name AS "u_name?", u.reihenfolge AS "u_reihenfolge?",
                u.lehrwerk_id AS "u_lehrwerk?",
                w.id AS "w_id?", w.name AS "w_name?", w.band AS "w_band?",
                w.schulfach_id AS "w_schulfach?", w.jahrgangsstufe_id AS "w_stufe?",
                f.id AS "f_id?", f.name AS "f_name?"
            FROM karteikarten_lernblock b
            LEFT JOIN karteikarten_lehrwerkunit u ON u.id = b.lehrwerk_unit_id
            LEFT JOIN karteikarten_lehrwerk w ON w.id = u.lehrwerk_id
            LEFT JOIN karteikarten_schulfach f ON f.id = COALESCE(w.schulfach_id, b.schulfach_id)
            ORDER BY b.name, b.id"#
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(BlockZeile::einordnen).collect())
    }

    async fn karten_des_blocks(&self, block: LernblockId) -> Ergebnis<Vec<Karte>> {
        let zeilen = sqlx::query_as!(
            KartenZeile,
            "SELECT id, lernblock_id, begriff, definition, beispiele, zusatz_label, zusatz_wert FROM karteikarten_karteikarte
             WHERE lernblock_id = ? ORDER BY begriff, id",
            block.get()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(Karte::from).collect())
    }

    async fn karte(&self, id: KarteId) -> Ergebnis<Option<Karte>> {
        let zeile = sqlx::query_as!(
            KartenZeile,
            "SELECT id, lernblock_id, begriff, definition, beispiele, zusatz_label, zusatz_wert FROM karteikarten_karteikarte
             WHERE id = ?",
            id.get()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(Karte::from))
    }

    async fn karten(&self, ids: &[KarteId]) -> Ergebnis<Vec<Karte>> {
        let liste = karten_json(ids);
        let zeilen = sqlx::query_as!(
            KartenZeile,
            "SELECT id, lernblock_id, begriff, definition, beispiele, zusatz_label, zusatz_wert FROM karteikarten_karteikarte
             WHERE id IN (SELECT value FROM json_each(?)) ORDER BY begriff, id",
            liste
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen.into_iter().map(Karte::from).collect())
    }

    async fn schulfaecher(&self) -> Ergebnis<Vec<Schulfach>> {
        let zeilen = sqlx::query!("SELECT id, name FROM karteikarten_schulfach ORDER BY name, id")
            .fetch_all(&self.pool)
            .await
            .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Schulfach {
                id: SchulfachId::from_trusted(z.id),
                name: z.name,
            })
            .collect())
    }

    async fn jahrgangsstufen(&self) -> Ergebnis<Vec<Jahrgangsstufe>> {
        let zeilen = sqlx::query!(
            "SELECT id, stufe, bezeichnung FROM karteikarten_jahrgangsstufe ORDER BY stufe, id"
        )
        .fetch_all(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeilen
            .into_iter()
            .map(|z| Jahrgangsstufe {
                id: JahrgangsstufeId::from_trusted(z.id),
                stufe: z.stufe,
                bezeichnung: z.bezeichnung,
            })
            .collect())
    }

    async fn lehrwerk(&self, id: LehrwerkId) -> Ergebnis<Option<Lehrwerk>> {
        let zeile = sqlx::query!(
            "SELECT id, name, band, schulfach_id, jahrgangsstufe_id FROM karteikarten_lehrwerk
             WHERE id = ?",
            id.get()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(|z| Lehrwerk {
            id: LehrwerkId::from_trusted(z.id),
            name: z.name,
            band: z.band,
            schulfach: z.schulfach_id.map(SchulfachId::from_trusted),
            jahrgangsstufe: z.jahrgangsstufe_id.map(JahrgangsstufeId::from_trusted),
        }))
    }

    async fn einheit(&self, id: EinheitId) -> Ergebnis<Option<Einheit>> {
        let zeile = sqlx::query!(
            "SELECT id, lehrwerk_id, name, reihenfolge FROM karteikarten_lehrwerkunit WHERE id = ?",
            id.get()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(fehler)?;
        Ok(zeile.map(|z| Einheit {
            id: EinheitId::from_trusted(z.id),
            lehrwerk: LehrwerkId::from_trusted(z.lehrwerk_id),
            name: z.name,
            reihenfolge: z.reihenfolge,
        }))
    }
}
