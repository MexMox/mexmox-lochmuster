// MexMox Lochmuster – SolidCraft-Plugin (MIT-Lizenz, https://github.com/MexMox/mexmox-lochmuster).
// Schneidet Lüftungsschlitze, runde Löcher oder Waben in eine ebene Fläche.

wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

struct Plugin;

/// Platz für Öffnungen, damit die 256 Befehle pro Lauf reichen.
const MAX_OEFFNUNGEN: usize = 200;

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
}

impl Form {
    /// Punkte auf dem Umriss, um den Rand nach außen verschoben.
    /// Liegen alle auf der Fläche, passt die Öffnung samt Randabstand hinein.
    fn pruefpunkte(&self, rand: f64) -> Vec<(f64, f64)> {
        let mut pts = Vec::new();
        let n = 8;
        match *self {
            Form::Kreis { u, v, r } => {
                for i in 0..n {
                    let a = std::f64::consts::TAU * i as f64 / n as f64;
                    pts.push((u + (r + rand) * a.cos(), v + (r + rand) * a.sin()));
                }
            }
            Form::Wabe { u, v, sw } => {
                let r = sw / 2.0 / (std::f64::consts::PI / 6.0).cos(); // Eckmaß / 2
                for i in 0..6 {
                    let a = std::f64::consts::TAU * i as f64 / 6.0; // Ecken links und rechts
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
        }
        pts
    }

    /// Die Mitte der Öffnung.
    fn mitte(&self) -> [f64; 2] {
        match *self {
            Form::Kreis { u, v, .. } | Form::Schlitz { u, v, .. } | Form::Wabe { u, v, .. } => [u, v],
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

/// Alle möglichen Öffnungen um die Flächenmitte (0, 0) erzeugen.
fn raster(p: &Value, breite_u: f64, hoehe_v: f64) -> Vec<Form> {
    let muster = p["muster"].as_str().unwrap_or("schlitze");
    let steg = zahl(p, "steg", 3.0);
    let rand = zahl(p, "rand", 5.0);
    let (pu, pv) = (breite_u - 2.0 * rand, hoehe_v - 2.0 * rand); // nutzbarer Platz
    let mut formen = Vec::new();
    match muster {
        "loecher" => {
            let d = zahl(p, "durchmesser", 5.0);
            let teilung = d + steg;
            let versetzt = p["versetzt"].as_bool().unwrap_or(true);
            let dv = if versetzt { teilung * 0.866_025 } else { teilung };
            for (j, v) in reihe(pv, d, dv).into_iter().enumerate() {
                let shift = if versetzt && j % 2 == 1 { teilung / 2.0 } else { 0.0 };
                for u in reihe(pu, d, teilung) {
                    formen.push(Form::Kreis { u: u + shift, v, r: d / 2.0 });
                }
            }
        }
        "waben" => {
            let sw = zahl(p, "schluesselweite", 8.0);
            let teilung = sw + steg; // Mitte zu Mitte, übereinander
            let du = teilung * 0.866_025; // Spaltenabstand
            for (i, u) in reihe(pu, sw, du).into_iter().enumerate() {
                let shift = if i % 2 == 1 { teilung / 2.0 } else { 0.0 };
                for v in reihe(pv, sw, teilung) {
                    formen.push(Form::Wabe { u, v: v + shift, sw });
                }
            }
        }
        _ => {
            let breite = zahl(p, "schlitzbreite", 4.0);
            let laenge = zahl(p, "schlitzlaenge", 40.0);
            let quer = p["richtung"].as_str() == Some("senkrecht");
            // entlang der Schlitze: Reihen; quer dazu: Schlitze nebeneinander
            let (platz_lang, platz_quer) = if quer { (pv, pu) } else { (pu, pv) };
            for lang in reihe(platz_lang, laenge, laenge + steg) {
                for q in reihe(platz_quer, breite, breite + steg) {
                    let (u, v) = if quer { (q, lang) } else { (lang, q) };
                    formen.push(Form::Schlitz { u, v, laenge, breite, quer });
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

        // d) Raster erzeugen und in die Flächenmitte schieben
        let mut formen = raster(&p, 2.0 * halb_u, 2.0 * halb_v);
        for f in formen.iter_mut() {
            match f {
                Form::Kreis { u, v, .. } | Form::Schlitz { u, v, .. } | Form::Wabe { u, v, .. } => {
                    *u += mu;
                    *v += mv;
                }
            }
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
                    let auf = ergebnis[i..i + n].iter().all(|e| e["class"] == "on" && e["face"] == name.as_str());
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
        let fertig = run("sketch.finish", json!({}))?;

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

        let _ = fertig;
        Ok(json!({"oeffnungen": behalten.len(), "skizze": skizzen_nr}).to_string())
    }
}

export!(Plugin);
