//! Import-Dateien-Probe (W6, KK-40, Widerspruch Nr. 25): Die Lerninhalt-Dateien im Repo
//! (`docs/input/json/`, Lehrwerke und Beispiele) gegen die strenge Prüfung von
//! `lerninhalt::lesen`. Die Django-Fassung prüfte Typen und Längen nicht; was sie annahm, muss die
//! Rust-Fassung auch annehmen, sonst lassen sich vorhandene Dateien nach dem Umschalten nicht mehr
//! hochladen. Ausgegeben werden nur Dateiname und Meldung (die Meldung nennt die Stelle, nie Inhalt).

use std::path::{Path, PathBuf};

use karteikarten_domain::lerninhalt;

fn dateien(ordner: &Path, liste: &mut Vec<PathBuf>) {
    let Ok(eintraege) = std::fs::read_dir(ordner) else {
        return;
    };
    for e in eintraege.flatten() {
        let p = e.path();
        if p.is_dir() {
            dateien(&p, liste);
        } else if p.extension().is_some_and(|x| x == "json")
            && p.file_name().is_some_and(|n| n != "lerninhalt_schema.json")
        {
            liste.push(p);
        }
    }
}

#[test]
fn alle_lerninhalt_dateien_des_repos_bestehen_die_strenge_pruefung() {
    let wurzel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/input/json");
    let mut liste = Vec::new();
    dateien(&wurzel, &mut liste);
    liste.sort();
    assert!(
        liste.len() >= 9,
        "Dateien fehlen unter {}",
        wurzel.display()
    );
    let mut abgewiesen = Vec::new();
    for p in &liste {
        let roh = std::fs::read(p).unwrap_or_default();
        let name = p.strip_prefix(&wurzel).unwrap_or(p).display().to_string();
        match lerninhalt::lesen(&roh) {
            Ok(_) => println!("ok         {name}"),
            Err(f) => {
                println!("abgewiesen {name}: {f}");
                abgewiesen.push(name);
            }
        }
    }
    assert!(abgewiesen.is_empty(), "abgewiesen: {abgewiesen:?}");
}
