//! Anschluss an die Chassis-Pakete: Zufall, Cookies, CSRF, Anmeldesperre, Formularfelder.
//!
//! Die Regeln stehen in den Paketen; hier liegt, was der Dienst nach deren Vertrag selbst liefern
//! muss: den Zufall (`getrandom`), das Lesen der Köpfe und den Stand der Fehlversuche (im
//! Arbeitsspeicher, Entscheidung E7). Das CSRF-Geheimnis wird aus dem Cookie und dem
//! Server-Geheimnis abgeleitet (E6, wie FinanceHub), damit auch ein Cookie der Django-Fassung gilt.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::{HeaderMap, header};
use chassis_zugang::{Regel, Schluessel, Stand};
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// 32 Byte Zufall. `None`, wenn das Betriebssystem keinen liefert.
pub fn zufall() -> Option<[u8; 32]> {
    let mut puffer = [0_u8; 32];
    getrandom::fill(&mut puffer).ok()?;
    Some(puffer)
}

/// Ein Salz für neue Kennwort-Hashes wie Django (22 Zeichen aus Buchstaben und Ziffern).
pub fn salz() -> Option<String> {
    const ZEICHEN: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let roh = zufall()?;
    Some(
        roh.iter()
            .take(22)
            .map(|b| char::from(ZEICHEN[usize::from(*b) % ZEICHEN.len()]))
            .collect(),
    )
}

/// Der Wert eines Cookies der Anfrage (über alle `Cookie`-Köpfe; leere Werte zählen nicht).
pub fn cookie_wert(kopf: &HeaderMap, name: &str) -> Option<String> {
    kopf.get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find_map(|zeile| chassis_sitzung::cookie::wert(zeile, name))
        .map(str::to_string)
}

/// CSRF nach `chassis-csrf`, mit dem Geheimnis aus Cookie und Server-Geheimnis abgeleitet.
pub struct Csrf {
    geheimnis: Vec<u8>,
}

impl Csrf {
    pub const fn neu(geheimnis: Vec<u8>) -> Self {
        Self { geheimnis }
    }

    fn abgeleitet(&self, cookie: &str) -> Option<String> {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.geheimnis).ok()?;
        mac.update(cookie.as_bytes());
        let roh: [u8; chassis_csrf::LAENGE] = mac.finalize().into_bytes().into();
        Some(chassis_csrf::geheimnis(roh))
    }

    /// Das Token für das Formular: bei jeder Antwort anders maskiert (BREACH).
    pub fn token(&self, cookie: &str) -> String {
        let (Some(g), Some(maske)) = (self.abgeleitet(cookie), zufall()) else {
            return String::new();
        };
        chassis_csrf::maskieren(&g, maske).unwrap_or_default()
    }

    pub fn stimmt(&self, cookie: &str, token: &str) -> bool {
        !cookie.is_empty()
            && !token.is_empty()
            && self
                .abgeleitet(cookie)
                .is_some_and(|g| chassis_csrf::passt(&g, token))
    }
}

fn sekunden() -> chassis_zugang::Zeitpunkt {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Der Stand der Fehlversuche je Adresse und Benutzername, nach der Regel aus `chassis-zugang`.
pub struct Sperre {
    regel: Regel,
    stand: Mutex<HashMap<Schluessel, Stand>>,
}

impl Sperre {
    pub fn neu(regel: Regel) -> Self {
        Self {
            regel,
            stand: Mutex::new(HashMap::new()),
        }
    }

    fn zugriff(&self) -> MutexGuard<'_, HashMap<Schluessel, Stand>> {
        self.stand.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn gesperrt(&self, schluessel: &Schluessel) -> bool {
        self.gesperrt_um(schluessel, sekunden())
    }

    fn gesperrt_um(&self, schluessel: &Schluessel, jetzt: chassis_zugang::Zeitpunkt) -> bool {
        let stand = self.zugriff().get(schluessel).copied().unwrap_or_default();
        chassis_zugang::ist_gesperrt(stand, self.regel, jetzt)
    }

    pub fn fehlversuch(&self, schluessel: &Schluessel) {
        let jetzt = sekunden();
        let mut karte = self.zugriff();
        let alt = karte.get(schluessel).copied().unwrap_or_default();
        karte.insert(
            schluessel.clone(),
            chassis_zugang::nach_fehlversuch(alt, self.regel, jetzt),
        );
    }

    pub fn erfolg(&self, schluessel: &Schluessel) {
        self.zugriff().remove(schluessel);
    }
}

/// Die Felder eines Formulars: `application/x-www-form-urlencoded` ganz, von
/// `multipart/form-data` nur die Textfelder (Dateien liest die Ansicht selbst, ab Welle 5).
pub fn formularfelder(kopf: &HeaderMap, roh: &[u8]) -> Vec<(String, String)> {
    let art = kopf
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if art.starts_with("application/x-www-form-urlencoded") {
        return urlencoded(roh);
    }
    if let Some(grenze) = art
        .split(';')
        .filter_map(|t| t.trim().strip_prefix("boundary="))
        .next()
    {
        return multipart_textfelder(roh, grenze.trim_matches('"'));
    }
    Vec::new()
}

fn prozent(text: &str) -> String {
    let b = text.as_bytes();
    let mut aus = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => aus.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(z) => {
                        aus.push(z);
                        i += 2;
                    }
                    None => aus.push(b'%'),
                }
            }
            z => aus.push(z),
        }
        i += 1;
    }
    String::from_utf8_lossy(&aus).into_owned()
}

pub fn urlencoded(roh: &[u8]) -> Vec<(String, String)> {
    String::from_utf8_lossy(roh)
        .split('&')
        .filter(|t| !t.is_empty())
        .map(|t| {
            let (k, w) = t.split_once('=').unwrap_or((t, ""));
            (prozent(k), prozent(w))
        })
        .collect()
}

fn multipart_textfelder(roh: &[u8], grenze: &str) -> Vec<(String, String)> {
    let text = String::from_utf8_lossy(roh);
    let trenner = format!("--{grenze}");
    text.split(trenner.as_str())
        .filter_map(|teil| {
            let (kopf, inhalt) = teil.split_once("\r\n\r\n")?;
            if kopf.contains("filename=") {
                return None;
            }
            let name = kopf.split("name=\"").nth(1)?.split('"').next()?;
            Some((
                name.to_string(),
                inhalt.strip_suffix("\r\n").unwrap_or(inhalt).to_string(),
            ))
        })
        .collect()
}

/// Die Dateien eines `multipart/form-data`-Körpers: Feldname, Dateiname, Inhalt (Bytes, nicht
/// dekodiert). Andere Inhaltstypen haben keine Dateien.
pub fn formulardateien(kopf: &HeaderMap, roh: &[u8]) -> Vec<(String, String, Vec<u8>)> {
    let art = kopf
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let Some(grenze) = art
        .split(';')
        .filter_map(|t| t.trim().strip_prefix("boundary="))
        .next()
    else {
        return Vec::new();
    };
    let trenner = format!("--{}", grenze.trim_matches('"')).into_bytes();
    let mut teile = Vec::new();
    let mut rest = roh;
    while let Some(pos) = finde(rest, &trenner) {
        let teil = &rest[..pos];
        rest = &rest[pos + trenner.len()..];
        let Some(kopfende) = finde(teil, b"\r\n\r\n") else {
            continue;
        };
        let kopftext = String::from_utf8_lossy(&teil[..kopfende]);
        let Some(datei) = kopftext
            .split("filename=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
        else {
            continue;
        };
        let Some(name) = kopftext
            .split("name=\"")
            .nth(1)
            .and_then(|r| r.split('"').next())
        else {
            continue;
        };
        let inhalt = &teil[kopfende + 4..];
        let inhalt = inhalt.strip_suffix(b"\r\n").unwrap_or(inhalt);
        teile.push((name.to_string(), datei.to_string(), inhalt.to_vec()));
    }
    teile
}

fn finde(heu: &[u8], nadel: &[u8]) -> Option<usize> {
    if nadel.is_empty() || heu.len() < nadel.len() {
        return None;
    }
    heu.windows(nadel.len()).position(|w| w == nadel)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn csrf_passt_nur_zum_eigenen_cookie_und_geheimnis() {
        let c = Csrf::neu(b"geheim".to_vec());
        let t = c.token("abc");
        assert!(c.stimmt("abc", &t));
        assert!(!c.stimmt("abd", &t));
        assert!(!c.stimmt("", &t));
        assert!(!Csrf::neu(b"anders".to_vec()).stimmt("abc", &t));
        let t2 = c.token("abc");
        assert_ne!(t, t2);
        assert!(c.stimmt("abc", &t2));
    }

    #[test]
    fn sperre_nach_der_regel() {
        let s = Sperre::neu(Regel {
            limit: 2,
            sperrzeit: Duration::from_secs(60),
        });
        let a = Schluessel::neu("1.2.3.4", "a");
        assert!(!s.gesperrt_um(&a, 100));
        s.fehlversuch(&a);
        s.fehlversuch(&a);
        assert!(s.gesperrt(&a));
        assert!(!s.gesperrt(&Schluessel::neu("1.2.3.4", "b")));
        s.erfolg(&a);
        assert!(!s.gesperrt(&a));
    }

    #[test]
    fn felder_aus_formular_und_multipart() {
        let mut k = HeaderMap::new();
        k.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/x-www-form-urlencoded"),
        );
        assert_eq!(
            formularfelder(&k, b"a=1&b=x+y%C3%A4&c"),
            vec![
                ("a".into(), "1".into()),
                ("b".into(), "x yä".into()),
                ("c".into(), String::new())
            ]
        );
        k.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("multipart/form-data; boundary=----g"),
        );
        let roh = b"------g\r\nContent-Disposition: form-data; name=\"csrfmiddlewaretoken\"\r\n\r\ntok\r\n------g\r\nContent-Disposition: form-data; name=\"csv_file\"; filename=\"a.csv\"\r\n\r\nx;y\r\n------g--\r\n";
        assert_eq!(
            formularfelder(&k, roh),
            vec![("csrfmiddlewaretoken".into(), "tok".into())]
        );
        assert_eq!(salz().map(|s| s.len()), Some(22));
    }

    #[test]
    fn dateien_aus_multipart() {
        let mut kopf = HeaderMap::new();
        kopf.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("multipart/form-data; boundary=xx"),
        );
        let roh = b"--xx\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\n1\r\n--xx\r\nContent-Disposition: form-data; name=\"f\"; filename=\"k.csv\"\r\nContent-Type: text/csv\r\n\r\nH\xe4us;x\r\n--xx--\r\n";
        let d = formulardateien(&kopf, roh);
        assert_eq!(d.len(), 1);
        assert_eq!((d[0].0.as_str(), d[0].1.as_str()), ("f", "k.csv"));
        assert_eq!(d[0].2, b"H\xe4us;x".to_vec());
    }
}
