# Changelog

## 0.2.0 – 2026-12-20

- Drei neue Muster / three new patterns: **Quadrate** (mit Eckenradius, optional versetzt), **Rauten** (diagonales Gitter), **Lochkreis** (Löcher in Ringen um die Mitte, z. B. Lautsprechergitter).
- Lüftungsschlitze: neue Option **Reihen versetzt** (Ziegelmuster).
- Alle versetzten Muster (Löcher, Waben, Quadrate, Rauten, Ziegel-Schlitze) liegen jetzt spiegelsymmetrisch zur Flächenmitte – die Ecken sind gleichmäßig besetzt. Das Plugin wählt automatisch die Variante, in die mehr Öffnungen passen.
- Öffnungen außerhalb der Fläche werden jetzt vorab aussortiert – weniger Prüfbefehle, sehr feine Muster auf großen Flächen laufen nicht mehr ins Befehlslimit.

## 0.1.1 – 2026-12-19

- Neuer Name / new name: **MexMox Vent & Hole Patterns**. Die id `mexmox-lochmuster` bleibt, installierte Plugins werden normal aktualisiert.
- Release-Workflow repariert.

## 0.1.0 – 2026-12-19

Erste Veröffentlichung / First release.

- Drei Muster: Lüftungsschlitze (waagerecht oder senkrecht), runde Löcher (gerade oder versetzt), Sechseck-Waben.
- Einstellbar: Rand zur Flächenkante, Steg zwischen den Öffnungen, Tiefe (0 = ganz durch).
- Öffnungen, die nicht vollständig auf die Fläche passen, werden weggelassen – funktioniert auch auf runden und unregelmäßigen Flächen.
- Höchstens 200 Öffnungen pro Lauf; passt nichts, meldet das Plugin „kein Platz“.
