---
title: Übersicht
description: "Alle Seiten der Keybund-Doku auf einen Blick: Installation, erste Schritte, die App, Kommandozeile, Fehlersuche und wie Keybund funktioniert."
---

# Keybund-Dokumentation { #keybund-documentation }

Keybund gibt jedem Git-Ordner, jedem GitHub-, GitLab- oder Bitbucket-Konto und jedem Server seinen eigenen
SSH-Key. So nehmen `git` und `ssh` den richtigen – auch wenn Keybund nicht läuft.

Es läuft unter Linux (KDE, GNOME und andere, X11 und Wayland) und macOS ab Version 11, noch nicht unter Windows.
Die App spricht Deutsch und Englisch (nach der Systemsprache), die Kommandozeile Englisch. Die verlinkten Seiten
sind auf Englisch.

Auch als Website mit Suche: **https://firsttris.github.io/keybund/de/**

![Ein Key in Keybund: wo er benutzt wird – Standard für Git, ein Git-Ordner, ein GitHub-Konto und ein Server](../screenshot-key.png)

| | |
|---|---|
| [Installation](../installation.md) | AppImage, .deb, Kommandozeile, aus dem Quellcode bauen, deinstallieren |
| [Erste Schritte](../getting-started.md) | dein erster Key, GitHub, ein Git-Ordner, ein Server, `~/.ssh/config` übernehmen |
| [Typische Einrichtungen](../guides.md) | zwei GitHub-Konten, E-Mail je Kunde, Server und NAS, signierte Commits, Klonen |
| [Die App](../app.md) | jede Seite der Desktop-App |
| [Kommandozeile](../command-line.md) | jeder `keybund`-Befehl, Optionen, Exit-Codes, Skripte |
| [Konfiguration](../configuration.md) | `profiles.toml` Feld für Feld, Einstellungen, Prüfregeln |
| [Fehlersuche](../troubleshooting.md) | jede Prüfung im Doctor, typische Fehler und was du dagegen tust |
| [FAQ](../faq.md) | kurze Antworten auf häufige Fragen |
| [Was Keybund schreibt](../generated-files.md) | wie es funktioniert: jede erzeugte Datei, die Includes, Sicherungen |
| [Sicherheit und Host-Keys](../security.md) | private Keys, Passphrasen, Host-Keys, Dateirechte |
| [Architektur](../architecture.md) | von `profiles.toml` zu den Dateien, Entscheidungen beim Entwurf |
| [Module](../modules.md) | wo der Code liegt |
| [Entwicklung](../development.md) | Einrichtung, `just`-Rezepte, Mock-Backend, Releases |
| [Tests](../testing.md) | von Snapshot-Tests bis zu echtem `sshd` und Playwright |
| [Review 2026-10](../review-2026-10.md) | das Code-Review: behoben und offen |
