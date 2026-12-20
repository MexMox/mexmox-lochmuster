# MexMox Vent & Hole Patterns (Lochmuster) – SolidCraft-Plugin

![Icon](package/icons/lochmuster.svg)

Schneidet **Lüftungsschlitze**, **runde Löcher**, **Sechseck-Waben**, **Quadrate**, **Rauten** oder einen **Lochkreis** in eine ebene Fläche – mit Rand, Steg und Tiefe. Ideal für Gehäusedeckel, Lüftungsgitter, Lautsprecherabdeckungen und leichte Platten für den 3D-Druck.

*English below.*

![Alle Muster: Schlitze, Waben, Löcher, Quadrate, Rauten, Lochkreis und Ziegelmuster](docs/screenshots/01-uebersicht.png)

## Funktionen

| Muster | Einstellungen |
|---|---|
| Lüftungsschlitze | Schlitzbreite, Schlitzlänge, Richtung (waagerecht / senkrecht), versetzte Reihen (Ziegelmuster) ein/aus |
| Runde Löcher | Durchmesser, versetzte Reihen ein/aus |
| Sechseck-Waben | Schlüsselweite (Abstand der Flachseiten) |
| Quadrate | Kantenlänge, Eckenradius (0 = scharf), versetzte Reihen ein/aus |
| Rauten | Rautengröße (Spitze zu Spitze), diagonales Gitter mit gleichmäßigem Steg |
| Lochkreis | Lochdurchmesser, Loch in der Mitte ein/aus – runde Löcher in Ringen um die Flächenmitte, ideal für Lautsprechergitter und runde Deckel |
| Alle | Steg zwischen den Öffnungen, Rand zur Flächenkante, Tiefe (0 = ganz durch) |

- Das Muster wird mittig auf der Fläche verteilt.
- Öffnungen, die nicht komplett auf die Fläche passen, werden weggelassen – das funktioniert auch auf runden Scheiben, Flächen mit Aussparungen und Seitenflächen.
- Ergebnis ist eine normale Skizze plus Extrusion (Schnitt) im Verlauf – du kannst beides danach wie gewohnt bearbeiten.

## Bilder

| | |
|---|---|
| ![Lüftungsschlitze](docs/screenshots/03-deckel-lueftungsschlitze.png) | ![Runde Löcher](docs/screenshots/04-scheibe-runde-loecher.png) |
| ![Waben und Schlitze](docs/screenshots/02-gehaeuse-waben-schlitze.png) | ![Dialog mit Vorschau](docs/screenshots/05-dialog-vorschau.png) |
| ![Quadrate mit Eckenradius](docs/screenshots/06-platte-quadrate.png) | ![Rauten](docs/screenshots/07-platte-rauten.png) |
| ![Lochkreis als Lautsprechergitter](docs/screenshots/08-lautsprecher-lochkreis.png) | ![Versetzte Schlitze (Ziegelmuster)](docs/screenshots/09-deckel-ziegel-schlitze.png) |

3D-Dateien aller sieben Beispiele zum Anschauen oder Drucken: [`docs/3d/`](docs/3d/) (eine 3MF mit allen Teilen, dazu je eine STL).

## Benutzung

1. **Modell › Erweiterungen › Lochmuster** öffnen.
2. Eine **ebene Fläche** im Modell anklicken.
3. Muster wählen, Maße eintragen, **Muster schneiden**.

## Installation

- **Workshop:** <https://workshop.solidcraft.io/plugin/MexMox/mexmox-lochmuster> → *Open in SolidCraft*.
- **Datei:** `mexmox-lochmuster-0.2.0.zip` aus den [Releases](https://github.com/MexMox/mexmox-lochmuster/releases) laden, in SolidCraft *Plugin installieren…* wählen.

Updates kommen automatisch über GitHub-Releases (`updates.github`).

## Berechtigungen

Das Plugin braucht **keine Datei-, Ordner- oder Netzwerkrechte**. Es ruft nur diese SolidCraft-Befehle auf:
`model.faces`, `sketch.create`, `sketch.inspect`, `sketch.circle.center`, `sketch.polygon.circumscribed`, `sketch.slot.center_to_center`, `sketch.rectangle.center`, `sketch.rectangle.rounded`, `sketch.finish`, `sketch.cancel`, `inspect.classify_points`, `solid.extrude`.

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

**MexMox Vent & Hole Patterns** cuts ventilation slots (optionally staggered), round holes, a hexagon honeycomb, squares (optionally rounded), diamonds or a circular hole pattern (speaker grille) into a flat face of a SolidCraft model, with edge margin, web width and depth (0 = through all). The pattern is centred on the face; openings that would not fit completely are left out, so it also works on discs and irregular faces. The result is an ordinary sketch and a cut extrude in the history.

Usage: *Model › Extensions › Lochmuster*, pick a flat face, choose the pattern, *Muster schneiden*. The dialog is in German: *Schlitze* = slots, *Löcher* = holes, *Waben* = honeycomb, *Quadrate* = squares, *Rauten* = diamonds, *Lochkreis* = circular pattern, *Steg* = web between openings, *Rand* = edge margin, *Tiefe* = depth.

No file, folder or network permissions. Up to 200 openings per run. Tested with SolidCraft 0.67.1 and 0.68.0.

## Lizenz / License

MIT – siehe [LICENSE](LICENSE). Das Icon ist eine eigene Zeichnung (siehe [ATTRIBUTION.md](ATTRIBUTION.md)). Kein Code, Icon oder Text aus anderer CAD-Software.

SolidCraft ist ein Projekt von Tangency Labs; dieses Plugin ist ein unabhängiges Community-Plugin und nicht von Tangency Labs.
