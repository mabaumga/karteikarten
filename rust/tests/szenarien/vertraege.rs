//! Vertragstests der Bestands-Ports: jeder Fall läuft gegen jeden Datenbank-Adapter (Speicher,
//! ab Welle 2 SQLite). Inhalt kommt mit den Ports in Welle 1.

use karteikarten_db_memory::Speicher;

#[test]
fn speicher_laesst_sich_anlegen() {
    let _ = Speicher::neu();
}
