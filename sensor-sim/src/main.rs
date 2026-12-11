//! Simulateur de capteurs Ramage.
//!
//! Toutes les `RAMAGE_INTERVAL_S` secondes, chaque capteur simulé « enregistre » 30 secondes
//! de paysage sonore (selon son habitat et l'heure qu'il est) et l'envoie à l'API, exactement
//! comme le fera un vrai enregistreur (RAM-024).
//!
//! Variables d'environnement :
//! - `RAMAGE_API` : URL de l'API (défaut `http://localhost:8000`)
//! - `RAMAGE_SENSORS` : identifiants des capteurs à simuler (défaut `1,2,3,4,5`)
//! - `RAMAGE_INTERVAL_S` : intervalle entre deux enregistrements (défaut 300)
//!
//! Mode hors ligne : `cargo run -p ramage-sensor-sim -- --out ./sons` écrit un fichier WAV
//! par capteur dans le dossier indiqué, sans contacter l'API.

use ramage_engine::synth::{self, Habitat, Scene};
use ramage_engine::wav;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, thread};

/// Habitat simulé d'un capteur. Doit rester cohérent avec les capteurs de démo de l'API (api/src/seed.rs).
fn habitat_of(sensor_id: u32) -> Habitat {
    match sensor_id % 3 {
        1 => Habitat::Forest,
        2 => Habitat::Park,
        _ => Habitat::Garden,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let api = env::var("RAMAGE_API").unwrap_or_else(|_| "http://localhost:8000".into());
    let sensors: Vec<u32> = env::var("RAMAGE_SENSORS")
        .unwrap_or_else(|_| "1,2,3,4,5".into())
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    let interval: u64 = env::var("RAMAGE_INTERVAL_S")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(300);

    if let Some(pos) = args.iter().position(|a| a == "--out") {
        let dir = args.get(pos + 1).map(String::as_str).unwrap_or("sons");
        fs::create_dir_all(dir).expect("impossible de créer le dossier de sortie");
        for &id in &sensors {
            let audio = record(id);
            let path = format!("{dir}/capteur-{id}.wav");
            fs::write(&path, wav::write(&audio)).expect("écriture du WAV impossible");
            println!("✔ {path}");
        }
        return;
    }

    println!(
        "🎙️  Simulation de {} capteur(s) vers {api}, un enregistrement toutes les {interval} s",
        sensors.len()
    );
    loop {
        for &id in &sensors {
            let audio = record(id);
            match post_recording(&api, id, &now_iso8601(), &wav::write(&audio)) {
                Ok(status) => println!("capteur {id} → HTTP {status}"),
                Err(e) => eprintln!("capteur {id} → échec de l'envoi : {e}"),
            }
        }
        // TODO: À implémenter par le développeur (RAM-014) — mettre en file d'attente sur disque les
        // enregistrements non envoyés et les renvoyer quand l'API redevient joignable.
        thread::sleep(Duration::from_secs(interval));
    }
}

fn record(sensor_id: u32) -> wav::Audio {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let hour = ((secs / 3600) % 24) as u32;
    synth::generate(&Scene::for_hour(
        habitat_of(sensor_id),
        hour,
        secs ^ sensor_id as u64,
    ))
}

/// Envoie un WAV à `POST /api/recordings` en HTTP/1.1 brut (pas de dépendance à un client HTTP).
fn post_recording(
    api: &str,
    sensor_id: u32,
    recorded_at: &str,
    body: &[u8],
) -> std::io::Result<u16> {
    let host_port = api.trim_start_matches("http://").trim_end_matches('/');
    let mut stream = TcpStream::connect(host_port)?;
    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
    let head = format!(
        "POST /api/recordings?sensor_id={sensor_id}&recorded_at={recorded_at} HTTP/1.1\r\n\
         Host: {host_port}\r\nContent-Type: audio/wav\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    let status = response
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    Ok(status)
}

/// Date et heure UTC courantes au format `2026-12-11T20:15:00Z`.
fn now_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Conversion jours depuis 1970 → date grégorienne (algorithme de Howard Hinnant).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_433), (2025, 12, 11));
    }
}
