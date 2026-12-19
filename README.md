# MexMox Vent & Hole Patterns (Lochmuster) – SolidCraft-Plugin

![Icon](package/icons/lochmuster.svg)

Schneidet **Lüftungsschlitze**, **runde Löcher** oder **Sechseck-Waben** in eine ebene Fläche – mit Rand, Steg und Tiefe. Ideal für Gehäusedeckel, Lüftungsgitter, Lautsprecherabdeckungen und leichte Platten für den 3D-Druck.

*English below.*

![Lochmuster auf Deckel, Gehäuse und Scheibe](docs/screenshots/01-uebersicht.png)

## Funktionen

| Muster | Einstellungen |
|---|---|
| Lüftungsschlitze | Schlitzbreite, Schlitzlänge, Richtung (waagerecht / senkrecht) |
| Runde Löcher | Durchmesser, versetzte Reihen ein/aus |
| Sechseck-Waben | Schlüsselweite (Abstand der Flachseiten) |
| Alle | Steg zwischen den Öffnungen, Rand zur Flächenkante, Tiefe (0 = ganz durch) |

- Das Muster wird mittig auf der Fläche verteilt.
- Öffnungen, die nicht komplett auf die Fläche passen, werden weggelassen – das funktioniert auch auf runden Scheiben, Flächen mit Aussparungen und Seitenflächen.
- Ergebnis ist eine normale Skizze plus Extrusion (Schnitt) im Verlauf – du kannst beides danach wie gewohnt bearbeiten.

## Bilder

| | |
|---|---|
| ![Lüftungsschlitze](docs/screenshots/03-deckel-lueftungsschlitze.png) | ![Runde Löcher](docs/screenshots/04-scheibe-runde-loecher.png) |
| ![Waben und Schlitze](docs/screenshots/02-gehaeuse-waben-schlitze.png) | ![Dialog mit Vorschau](docs/screenshots/05-dialog-vorschau.png) |

3D-Dateien der Beispiele zum Anschauen oder Drucken: [`docs/3d/`](docs/3d/) (3MF und STL).

## Benutzung

1. **Modell › Erweiterungen › Lochmuster** öffnen.
2. Eine **ebene Fläche** im Modell anklicken.
3. Muster wählen, Maße eintragen, **Muster schneiden**.

## Installation

- **Workshop:** <https://workshop.solidcraft.io/plugin/MexMox/mexmox-lochmuster> → *Open in SolidCraft*.
- **Datei:** `mexmox-lochmuster-0.1.1.zip` aus den [Releases](https://github.com/MexMox/mexmox-lochmuster/releases) laden, in SolidCraft *Plugin installieren…* wählen.

Updates kommen automatisch über GitHub-Releases (`updates.github`).

## Berechtigungen

Das Plugin braucht **keine Datei-, Ordner- oder Netzwerkrechte**. Es ruft nur diese SolidCraft-Befehle auf:
`model.faces`, `sketch.create`, `sketch.inspect`, `sketch.circle.center`, `sketch.polygon.circumscribed`, `sketch.slot.center_to_center`, `sketch.finish`, `sketch.cancel`, `inspect.classify_points`, `solid.extrude`.

## Grenzen

- Höchstens **200 Öffnungen** pro Lauf (SolidCraft erlaubt 256 Befehle pro Plugin-Lauf). Bei mehr wird das Muster mittig auf 200 begrenzt – größere Öffnungen oder Stege wählen.
- Nur ebene Flächen; gewölbte Flächen werden abgelehnt.
- Die Dialogtexte sind auf Deutsch.
- Getestet mit SolidCraft 0.67.1 und 0.68.0.

## Selbst bauen

Voraussetzungen: Rust mit Ziel `wasm32-unknown-unknown`, [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools).

```sh
./build.sh        # Linux/macOS
bauen.cmd         # Windows
```

Ergebnis: `dist/mexmox-lochmuster-<version>.zip`. Neue Version veröffentlichen: Version in `package/plugin.json` und `Cargo.toml` erhöhen, `release-notes/v<version>.md` anlegen, Tag `v<version>` pushen – der Workflow baut das Zip und erstellt das Release.

## Video

Wie das Plugin Schritt für Schritt entsteht: *SolidCraft Projekt #33: Eigenes Plugin schreiben – Lüftungsgitter & Lochmuster auf jeder Fläche* auf dem MexMox-YouTube-Kanal.

---

## English

**MexMox Vent & Hole Patterns** cuts ventilation slots, round holes or a hexagon honeycomb into a flat face of a SolidCraft model, with edge margin, web width and depth (0 = through all). The pattern is centred on the face; openings that would not fit completely are left out, so it also works on discs and irregular faces. The result is an ordinary sketch and a cut extrude in the history.

Usage: *Model › Extensions › Lochmuster*, pick a flat face, choose the pattern, *Muster schneiden*. The dialog is in German: *Schlitze* = slots, *Löcher* = holes, *Waben* = honeycomb, *Steg* = web between openings, *Rand* = edge margin, *Tiefe* = depth.

No file, folder or network permissions. Up to 200 openings per run. Tested with SolidCraft 0.67.1 and 0.68.0.

## Lizenz / License

MIT – siehe [LICENSE](LICENSE). Das Icon ist eine eigene Zeichnung (siehe [ATTRIBUTION.md](ATTRIBUTION.md)). Kein Code, Icon oder Text aus anderer CAD-Software.

SolidCraft ist ein Projekt von Tangency Labs; dieses Plugin ist ein unabhängiges Community-Plugin und nicht von Tangency Labs.
