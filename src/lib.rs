// MexMox Lochmuster – SolidCraft-Plugin (MIT-Lizenz, https://github.com/MexMox/mexmox-lochmuster).
// Schneidet Lüftungsschlitze, runde Löcher, Waben, Quadrate, Rauten oder einen Lochkreis
// in eine ebene Fläche.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};
use std::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2, TAU};

struct Plugin;

/// Platz für Öffnungen, damit die 256 Befehle pro Lauf reichen.
const MAX_OEFFNUNGEN: usize = 200;

/// Höchstens so viele Kandidaten werden von SolidCraft geprüft
/// (je Prüfung bis 256 Punkte = ein Befehl).
const MAX_KANDIDATEN: usize = 1500;

// ---------- 1. Hilfsfunktionen ----------

/// Einen SolidCraft-Befehl ausführen und die Antwort als JSON lesen.
fn run(befehl: &str, args: Value) -> Result<Value, PluginError> {
    let antwort = commands::run(befehl, &args.to_string())?;
    Ok(serde_json::from_str(&antwort).unwrap_or(Value::Null))
}

/// Eine Zahl aus dem Dialog lesen (mit Standardwert).
fn zahl(p: &Value, name: &str, standard: f64) -> f64 {
    p[name].as_f64().unwrap_or(standard)
}

/// Einen Schalter aus dem Dialog lesen (mit Standardwert).
fn schalter(p: &Value, name: &str, standard: bool) -> bool {
    p[name].as_bool().unwrap_or(standard)
}

/// Fehlermeldung für ein Dialogfeld.
fn feld_fehler(feld: &str, grund: &str) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: feld.into(), reason: grund.into() })
}

/// Einen 3D-Vektor [x, y, z] aus JSON lesen.
fn vec3(v: &Value) -> [f64; 3] {
    [v[0].as_f64().unwrap_or(0.0), v[1].as_f64().unwrap_or(0.0), v[2].as_f64().unwrap_or(0.0)]
}

fn punkt(o: [f64; 3], x: [f64; 3], y: [f64; 3], u: f64, v: f64) -> [f64; 3] {
    [o[0] + u * x[0] + v * y[0], o[1] + u * x[1] + v * y[1], o[2] + u * x[2] + v * y[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// ---------- 2. Die Formen ----------

/// Eine Öffnung in Skizzen-Koordinaten (u, v).
enum Form {
    Kreis { u: f64, v: f64, r: f64 },
    Schlitz { u: f64, v: f64, laenge: f64, breite: f64, quer: bool },
    Wabe { u: f64, v: f64, sw: f64 },
    /// Quadrat mit Kantenlänge a und Eckenradius er (0 = scharfe Ecken).
    Quadrat { u: f64, v: f64, a: f64, er: f64 },
    /// Raute (auf der Spitze stehendes Quadrat), d = Eckmaß von Spitze zu Spitze.
    Raute { u: f64, v: f64, d: f64 },
}

impl Form {
    /// Punkte auf dem Umriss, um den Rand nach außen verschoben.
    /// Liegen alle auf der Fläche, passt die Öffnung samt Randabstand hinein.
    fn pruefpunkte(&self, rand: f64) -> Vec<(f64, f64)> {
        let mut pts = Vec::new();
        match *self {
            Form::Kreis { u, v, r } => {
                let n = 8;
                for i in 0..n {
                    let a = TAU * i as f64 / n as f64;
                    pts.push((u + (r + rand) * a.cos(), v + (r + rand) * a.sin()));
                }
            }
            Form::Wabe { u, v, sw } => {
                let r = sw / 2.0 / (PI / 6.0).cos(); // Eckmaß / 2
                for i in 0..6 {
                    let a = TAU * i as f64 / 6.0; // Ecken links und rechts
                    pts.push((u + (r + rand) * a.cos(), v + (r + rand) * a.sin()));
                }
            }
            Form::Schlitz { u, v, laenge, breite, quer } => {
                let (hl, hb) = ((laenge / 2.0) + rand, (breite / 2.0) + rand);
                let (hx, hy) = if quer { (hb, hl) } else { (hl, hb) };
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, -1.0), (0.0, 1.0)] {
                    pts.push((u + sx * hx, v + sy * hy));
                }
            }
            Form::Quadrat { u, v, a, .. } => {
                let h = a / 2.0 + rand;
                for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
                    pts.push((u + sx * h, v + sy * h));
                }
            }
            Form::Raute { u, v, d } => {
                // Spitzen: um rand·√2 nach außen (Rand steht senkrecht auf den Kanten)
                let s = d / 2.0 + rand * SQRT_2;
                for (sx, sy) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
                    pts.push((u + sx * s, v + sy * s));
                }
                // Kantenmitten: Inkreisradius + Rand, unter 45°
                let m = (d / 2.0 * FRAC_1_SQRT_2 + rand) * FRAC_1_SQRT_2;
                for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    pts.push((u + sx * m, v + sy * m));
                }
            }
        }
        pts
    }

    /// Die Mitte der Öffnung.
    fn mitte(&self) -> [f64; 2] {
        let (u, v) = self.uv();
        [u, v]
    }

    fn uv(&self) -> (f64, f64) {
        match *self {
            Form::Kreis { u, v, .. }
            | Form::Schlitz { u, v, .. }
            | Form::Wabe { u, v, .. }
            | Form::Quadrat { u, v, .. }
            | Form::Raute { u, v, .. } => (u, v),
        }
    }

    /// Die Öffnung verschieben.
    fn schieben(&mut self, du: f64, dv: f64) {
        match self {
            Form::Kreis { u, v, .. }
            | Form::Schlitz { u, v, .. }
            | Form::Wabe { u, v, .. }
            | Form::Quadrat { u, v, .. }
            | Form::Raute { u, v, .. } => {
                *u += du;
                *v += dv;
            }
        }
    }

    /// Die Öffnung in die offene Skizze zeichnen (ein Befehl pro Öffnung).
    fn zeichnen(&self) -> Result<(), PluginError> {
        match *self {
            Form::Kreis { u, v, r } => {
                run("sketch.circle.center", json!({"center": [u, v], "radius": r}))?;
            }
            Form::Wabe { u, v, sw } => {
                // Sechseck um einen Kreis mit Radius SW/2, Kanten oben und unten
                run("sketch.polygon.circumscribed", json!({"center": [u, v], "radius": sw / 2.0, "sides": 6}))?;
            }
            Form::Schlitz { u, v, laenge, breite, quer } => {
                let a = (laenge - breite) / 2.0; // Mitte bis Bogenmitte
                let (p0, p1) = if quer { ([u, v - a], [u, v + a]) } else { ([u - a, v], [u + a, v]) };
                run("sketch.slot.center_to_center", json!({"p0": p0, "p1": p1, "width": breite}))?;
            }
            Form::Quadrat { u, v, a, er } => {
                let h = a / 2.0;
                if er > 0.0 {
                    run("sketch.rectangle.rounded", json!({
                        "p0": [u - h, v - h], "p1": [u + h, v + h], "radius": er
                    }))?;
                } else {
                    run("sketch.rectangle.center", json!({"center": [u, v], "corner": [u + h, v + h]}))?;
                }
            }
            Form::Raute { u, v, d } => {
                // Viereck um 45° gedreht: Ecken links, oben, rechts, unten
                // (ohne Winkel zeichnet SolidCraft ein gerades Quadrat)
                run("sketch.polygon.circumscribed", json!({
                    "center": [u, v], "radius": d / 2.0 * FRAC_1_SQRT_2, "sides": 4, "angle": 45
                }))?;
            }
        }
        Ok(())
    }
}

// ---------- 3. Das Raster ----------

/// Mittelpunkte in einer Reihe, zur Mitte (0) symmetrisch.
/// platz: nutzbare Länge, groesse: Öffnung, teilung: Mitte zu Mitte.
/// Zwei Plätze mehr als nötig; was nicht passt, fällt später weg.
fn reihe(platz: f64, groesse: f64, teilung: f64) -> Vec<f64> {
    let n = ((platz - groesse) / teilung).floor().max(0.0) as i64 + 1 + 2;
    (0..n).map(|i| (i as f64 - (n - 1) as f64 / 2.0) * teilung).collect()
}

/// Versetztes Gitter, spiegelsymmetrisch zur Mitte (0, 0) in beiden Richtungen.
/// Reihen liegen bei i·reihen_teil (i = …, −1, 0, 1, …), damit es eine Mittelreihe gibt.
/// Jede zweite Reihe ist um eine halbe Spaltenteilung versetzt; `mitte_versetzt`
/// wählt, ob die Mittelreihe zu den versetzten gehört.
/// Ergebnis: (entlang der Reihe, quer zur Reihe).
fn gitter_versetzt(
    platz_entlang: f64,
    platz_quer: f64,
    spalten_teil: f64,
    reihen_teil: f64,
    mitte_versetzt: bool,
) -> Vec<(f64, f64)> {
    let m = (platz_quer / 2.0 / reihen_teil).ceil() as i64 + 1;
    let n = (platz_entlang / 2.0 / spalten_teil).ceil() as i64 + 1;
    let mut pts = Vec::new();
    for i in -m..=m {
        let versetzt = (i.rem_euclid(2) == 1) != mitte_versetzt;
        let q = i as f64 * reihen_teil;
        for k in -n..=n {
            let l = (k as f64 + if versetzt { 0.5 } else { 0.0 }) * spalten_teil;
            pts.push((l, q));
        }
    }
    pts
}

/// Wie viele Öffnungen liegen samt Rand im Rechteck ±hu × ±hv?
fn passen(formen: &[Form], hu: f64, hv: f64, rand: f64) -> usize {
    formen
        .iter()
        .filter(|f| f.pruefpunkte(rand).iter().all(|&(u, v)| u.abs() <= hu + 1e-6 && v.abs() <= hv + 1e-6))
        .count()
}

/// Beide symmetrischen Varianten eines versetzten Musters bauen und die nehmen,
/// in die mehr Öffnungen passen (bei Gleichstand die mit gerader Mittelreihe).
fn beste_variante(bauen: impl Fn(bool) -> Vec<Form>, hu: f64, hv: f64, rand: f64) -> Vec<Form> {
    let a = bauen(false);
    let b = bauen(true);
    if passen(&b, hu, hv, rand) > passen(&a, hu, hv, rand) { b } else { a }
}

/// Alle möglichen Öffnungen um die Flächenmitte (0, 0) erzeugen.
fn raster(p: &Value, breite_u: f64, hoehe_v: f64) -> Vec<Form> {
    let muster = p["muster"].as_str().unwrap_or("schlitze");
    let steg = zahl(p, "steg", 3.0);
    let rand = zahl(p, "rand", 5.0);
    let (pu, pv) = (breite_u - 2.0 * rand, hoehe_v - 2.0 * rand); // nutzbarer Platz
    let (hu, hv) = (breite_u / 2.0, hoehe_v / 2.0);
    let mut formen = Vec::new();
    match muster {
        "loecher" => {
            let d = zahl(p, "durchmesser", 5.0);
            let teilung = d + steg;
            let r = d / 2.0;
            if schalter(p, "versetzt", true) {
                let dv = teilung * 0.866_025;
                formen = beste_variante(
                    |mv| gitter_versetzt(pu, pv, teilung, dv, mv).into_iter()
                        .map(|(u, v)| Form::Kreis { u, v, r }).collect(),
                    hu, hv, rand,
                );
            } else {
                for v in reihe(pv, d, teilung) {
                    for u in reihe(pu, d, teilung) {
                        formen.push(Form::Kreis { u, v, r });
                    }
                }
            }
        }
        "waben" => {
            let sw = zahl(p, "schluesselweite", 8.0);
            let teilung = sw + steg; // Mitte zu Mitte, übereinander
            let du = teilung * 0.866_025; // Spaltenabstand
            // Spalten nebeneinander, jede zweite Spalte um eine halbe Teilung nach oben
            formen = beste_variante(
                |mv| gitter_versetzt(pv, pu, teilung, du, mv).into_iter()
                    .map(|(v, u)| Form::Wabe { u, v, sw }).collect(),
                hu, hv, rand,
            );
        }
        "quadrate" => {
            let a = zahl(p, "kantenlaenge", 6.0);
            // Eckenradius höchstens knapp unter der halben Kante
            let er = zahl(p, "eckenradius", 0.0).clamp(0.0, a / 2.0 * 0.98);
            let teilung = a + steg;
            if schalter(p, "quadrate_versetzt", false) {
                formen = beste_variante(
                    |mv| gitter_versetzt(pu, pv, teilung, teilung, mv).into_iter()
                        .map(|(u, v)| Form::Quadrat { u, v, a, er }).collect(),
                    hu, hv, rand,
                );
            } else {
                for v in reihe(pv, a, teilung) {
                    for u in reihe(pu, a, teilung) {
                        formen.push(Form::Quadrat { u, v, a, er });
                    }
                }
            }
        }
        "rauten" => {
            let d = zahl(p, "rautengroesse", 10.0);
            // Kanten benachbarter Rauten parallel im Abstand „steg“:
            // Reihenabstand h, Spaltenabstand 2h, jede zweite Reihe um h versetzt.
            let h = d / 2.0 + steg * FRAC_1_SQRT_2;
            formen = beste_variante(
                |mv| gitter_versetzt(pu, pv, 2.0 * h, h, mv).into_iter()
                    .map(|(u, v)| Form::Raute { u, v, d }).collect(),
                hu, hv, rand,
            );
        }
        "lochkreis" => {
            let d = zahl(p, "lk_durchmesser", 5.0);
            let teilung = d + steg;
            let mittelloch = schalter(p, "mittelloch", true);
            if mittelloch {
                formen.push(Form::Kreis { u: 0.0, v: 0.0, r: d / 2.0 });
            }
            // Ringe bis über die Ecken des nutzbaren Platzes hinaus
            let r_max = 0.5 * (pu.max(0.0).hypot(pv.max(0.0))) + teilung;
            let mut k = 1;
            while k as f64 * teilung <= r_max {
                let r = k as f64 * teilung;
                // so viele Löcher, dass die Sehne zwischen zwei Nachbarn ≥ Teilung bleibt
                let n = (PI / (1.0 / (2.0 * k as f64)).asin()).floor().max(1.0) as usize;
                // jeden zweiten Ring um eine halbe Teilung drehen – wirkt gleichmäßiger
                let start = if k % 2 == 0 { PI / n as f64 } else { 0.0 };
                for i in 0..n {
                    let a = start + TAU * i as f64 / n as f64;
                    formen.push(Form::Kreis { u: r * a.cos(), v: r * a.sin(), r: d / 2.0 });
                }
                k += 1;
            }
        }
        _ => {
            let breite = zahl(p, "schlitzbreite", 4.0);
            let laenge = zahl(p, "schlitzlaenge", 40.0);
            let quer = p["richtung"].as_str() == Some("senkrecht");
            // quer zu den Schlitzen: Reihen nebeneinander; entlang: Schlitze hintereinander
            let (platz_lang, platz_quer) = if quer { (pv, pu) } else { (pu, pv) };
            let schlitz = move |lang: f64, q: f64| {
                let (u, v) = if quer { (q, lang) } else { (lang, q) };
                Form::Schlitz { u, v, laenge, breite, quer }
            };
            if schalter(p, "schlitze_versetzt", false) {
                // Ziegelmuster: jede zweite Reihe um eine halbe Schlitzteilung versetzt
                formen = beste_variante(
                    |mv| gitter_versetzt(platz_lang, platz_quer, laenge + steg, breite + steg, mv)
                        .into_iter().map(|(l, q)| schlitz(l, q)).collect(),
                    hu, hv, rand,
                );
            } else {
                for q in reihe(platz_quer, breite, breite + steg) {
                    for lang in reihe(platz_lang, laenge, laenge + steg) {
                        formen.push(schlitz(lang, q));
                    }
                }
            }
        }
    }
    formen
}

// ---------- 4. Der Ablauf ----------

impl Guest for Plugin {
    fn execute(_entry: String, params: String) -> Result<String, PluginError> {
        let p: Value = serde_json::from_str(&params).map_err(|e| feld_fehler("params", &e.to_string()))?;

        // a) Die gewählte Fläche
        let flaeche = p["flaeche"][0].clone();
        if flaeche["type"] != "face" {
            return Err(feld_fehler("flaeche", "Bitte eine ebene Fläche wählen."));
        }
        let koerper = flaeche["body"].as_str().unwrap_or("").to_string();
        let klick = vec3(&flaeche["point"]);
        let rand = zahl(&p, "rand", 5.0);
        let tiefe = zahl(&p, "tiefe", 0.0);

        // b) Name und Mitte der Fläche
        let liste = run("model.faces", json!({"body": koerper}))?;
        let info = liste["faces"].as_array()
            .and_then(|fs| fs.iter().find(|f| f["index"] == flaeche["index"]).cloned())
            .ok_or_else(|| feld_fehler("flaeche", "Fläche nicht gefunden."))?;
        if info["surface_type"] != "plane" {
            return Err(feld_fehler("flaeche", "Bitte eine ebene Fläche wählen."));
        }
        let name = info["name"].as_str().unwrap_or("").to_string();
        let mitte = vec3(&info["centroid"]);

        // c) Skizze auf der Fläche anlegen und ihre Ebene lesen
        let neu = run("sketch.create", json!({
            "plane": {"face": klick, "body": koerper, "index": flaeche["index"]}
        }))?;
        let skizzen_nr = neu["sketch"].clone();
        let skizze = run("sketch.inspect", json!({}))?;
        let o = vec3(&skizze["plane"]["origin"]);
        let x = vec3(&skizze["plane"]["x_dir"]);
        let y = vec3(&skizze["plane"]["y_dir"]);
        let d = [mitte[0] - o[0], mitte[1] - o[1], mitte[2] - o[2]];
        let (mu, mv) = (dot(d, x), dot(d, y));

        // Größe: die Kanten der Fläche liegen als Projektion in der Skizze
        let (mut halb_u, mut halb_v) = (1.0_f64, 1.0_f64);
        for pt in skizze["points"].as_array().into_iter().flatten() {
            if pt["link"].is_string() {
                halb_u = halb_u.max((pt["at"][0].as_f64().unwrap_or(mu) - mu).abs());
                halb_v = halb_v.max((pt["at"][1].as_f64().unwrap_or(mv) - mv).abs());
            }
        }
        for c in skizze["curves"].as_array().into_iter().flatten() {
            if let (true, Some(r)) = (c["link"].is_string(), c["radius"].as_f64()) {
                let cu = c["center_at"][0].as_f64().unwrap_or(mu);
                let cv = c["center_at"][1].as_f64().unwrap_or(mv);
                halb_u = halb_u.max((cu - mu).abs() + r);
                halb_v = halb_v.max((cv - mv).abs() + r);
            }
        }

        // d) Raster erzeugen, in die Flächenmitte schieben und schon hier alles
        //    weglassen, was über das Rechteck um die Fläche hinausragt (spart Prüfbefehle).
        let eps = 1e-6;
        let formen: Vec<Form> = raster(&p, 2.0 * halb_u, 2.0 * halb_v)
            .into_iter()
            .filter(|f| {
                f.pruefpunkte(rand).iter().all(|&(u, v)| u.abs() <= halb_u + eps && v.abs() <= halb_v + eps)
            })
            .map(|mut f| {
                f.schieben(mu, mv);
                f
            })
            .collect();
        if formen.len() > MAX_KANDIDATEN {
            run("sketch.cancel", json!({}))?;
            return Err(feld_fehler("steg", &format!(
                "Das Muster ergibt zu viele Öffnungen (über {MAX_KANDIDATEN}). Bitte größere Öffnungen oder Stege wählen."
            )));
        }

        // e) Nur Öffnungen behalten, die mit Rand ganz auf der Fläche liegen.
        //    SolidCraft prüft bis zu 256 Punkte auf einmal.
        let mut behalten = Vec::new();
        let mut gruppe: Vec<(Form, usize)> = Vec::new();
        let mut punkte: Vec<[f64; 3]> = Vec::new();
        let mut formen = formen.into_iter().peekable();
        while let Some(f) = formen.next() {
            let pp = f.pruefpunkte(rand);
            punkte.extend(pp.iter().map(|&(u, v)| punkt(o, x, y, u, v)));
            gruppe.push((f, pp.len()));
            let voll = formen.peek().map_or(true, |n| punkte.len() + n.pruefpunkte(rand).len() > 256);
            if voll {
                let r = run("inspect.classify_points", json!({"body": koerper, "points": punkte}))?;
                let ergebnis = r["results"].as_array().cloned().unwrap_or_default();
                let mut i = 0;
                for (f, n) in gruppe.drain(..) {
                    let auf = ergebnis.get(i..i + n).is_some_and(|es| {
                        es.iter().all(|e| e["class"] == "on" && e["face"] == name.as_str())
                    });
                    if auf {
                        behalten.push(f);
                    }
                    i += n;
                }
                punkte.clear();
            }
        }
        if behalten.is_empty() {
            run("sketch.cancel", json!({}))?;
            return Err(feld_fehler("rand", "Auf der Fläche ist kein Platz für eine Öffnung. Kleinere Maße oder weniger Rand wählen."));
        }

        // f) Öffnungen zeichnen. Ein Plugin darf höchstens 256 Befehle pro Lauf senden.
        if behalten.len() > MAX_OEFFNUNGEN {
            run("sketch.cancel", json!({}))?;
            return Err(feld_fehler("steg", &format!(
                "{} Öffnungen sind zu viele (höchstens {MAX_OEFFNUNGEN}). Bitte größere Öffnungen oder Stege wählen.",
                behalten.len()
            )));
        }
        for f in &behalten {
            f.zeichnen()?;
        }
        run("sketch.finish", json!({}))?;

        // g) In den Körper schneiden: jede Öffnung über ihre Mitte wählen
        let profile: Vec<Value> = behalten.iter().map(|f| json!({"point": f.mitte()})).collect();
        let mut ausschnitt = json!({
            "sketch": skizzen_nr,
            "profiles": profile,
            "operation": "cut",
            "direction": "negative"
        });
        if tiefe > 0.0 {
            ausschnitt["distance"] = json!(tiefe);
        } else {
            ausschnitt["through_all"] = json!(true);
        }
        run("solid.extrude", ausschnitt)?;

        Ok(json!({"oeffnungen": behalten.len(), "skizze": skizzen_nr}).to_string())
    }
}

export!(Plugin);
