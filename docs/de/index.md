---
title: Automatisch der richtige SSH-Schlüssel
description: >-
  SSH-Schlüsselverwaltung für Linux und macOS: ein Schlüssel je Konto, Kunde und Server, die richtige Git-Identität
  je Ordner. Ohne Agent.
hide:
  - navigation
  - toc
---

<div class="showcase-hero" markdown>

<p class="showcase-kicker">SSH-Schlüsselverwaltung für Linux und macOS</p>

# Automatisch der richtige SSH-Schlüssel. { #the-right-ssh-key-automatically }

<p class="showcase-claim">Ein Schlüssel je GitHub-, GitLab- oder Bitbucket-Konto, je Kunde und je Server, die
richtige Git-E-Mail je Ordner. Darunter reine OpenSSH- und Git-Konfiguration: kein Agent, kein Daemon, nichts,
das weiterlaufen muss.</p>

[Loslegen](../installation.md){ .md-button .md-button--primary } [Quellcode auf GitHub](https://github.com/firsttris/keybund){ .md-button }

<p class="showcase-hinweis" markdown>Desktop-App und Kommandozeile, in Rust geschrieben, Open Source. [Alle Seiten im Überblick](overview.md)</p>

</div>

<div class="showcase-shot showcase-shot--hero" markdown>
![Keybund-App: ein Schlüssel und wo er benutzt wird – Standardschlüssel für Git, der Git-Ordner ~/dev/privat/, ein GitHub-Konto und ein Server, jeweils mit „Schlüssel hinzufügen“ und „Testen“](../screenshot-key-light.png#only-light){ width="1920" height="1200" }
![Keybund-App: ein Schlüssel und wo er benutzt wird – Standardschlüssel für Git, der Git-Ordner ~/dev/privat/, ein GitHub-Konto und ein Server, jeweils mit „Schlüssel hinzufügen“ und „Testen“](../screenshot-key.png#only-dark){ width="1920" height="1200" }
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Schlüssel</span>

## Sag, wo ein Schlüssel gilt, nicht wie { #say-where-a-key-belongs-not-how }

Erzeuge einen Ed25519-Schlüssel oder übernimm einen aus `~/.ssh`, dann gib einen Git-Ordner, ein GitHub-,
GitLab- oder Bitbucket-Konto oder einen Server an. Keybund schreibt die `Host`-Blöcke, die
`includeIf "gitdir:…"`-Regeln und die Git-Identitäten, richtig geordnet und mit `IdentitiesOnly`.

[Erste Schritte](../getting-started.md)
</div>
<div class="showcase-shot" markdown>
![Keybund-Übersicht: was zu tun ist, wie Keybund arbeitet, eine Karte je Schlüssel](../screenshot-home-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Keybund-Übersicht: was zu tun ist, wie Keybund arbeitet, eine Karte je Schlüssel](../screenshot-home.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Verbindungstest</span>

## Was ssh wirklich getan hat, in klaren Worten { #what-ssh-really-did-in-plain-words }

Verbindung, Host-Schlüssel, angebotener Schlüssel, akzeptierter Schlüssel, angemeldet als `@account`, Schritt
für Schritt aus `ssh -v` – und die Abhilfe, wenn etwas nicht stimmt.

[Die Schlüsselseite](../app.md#where-is-this-key-used)
</div>
<div class="showcase-shot" markdown>
![Verbindungstest Schritt für Schritt erklärt: mit github.com verbunden, Host-Schlüssel bekannt, Schlüssel angeboten und akzeptiert, angemeldet](../screenshot-test-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Verbindungstest Schritt für Schritt erklärt: mit github.com verbunden, Host-Schlüssel bekannt, Schlüssel angeboten und akzeptiert, angemeldet](../screenshot-test.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Welcher Schlüssel?</span>

## Fragt Git und ssh, statt zu raten { #asks-git-and-ssh-instead-of-guessing }

Gib einen Ordner oder Host ein: Keybund fragt `git config` und `ssh -G`, welcher Schlüssel, welche Datei und
welche Identität wirklich gelten – und warum.

[Welcher Schlüssel?](../app.md#which-key)
</div>
<div class="showcase-shot" markdown>
![Welcher Schlüssel in ~/dev/acme/app gilt: Schlüssel, Quelldatei über includeIf, Git-Identität, IdentitiesOnly, Agent](../screenshot-which-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Welcher Schlüssel in ~/dev/acme/app gilt: Schlüssel, Quelldatei über includeIf, Git-Identität, IdentitiesOnly, Agent](../screenshot-which.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Generierte Config</span>

## Genau das, was geschrieben wird { #exactly-what-is-written }

Jede Datei, die Keybund für einen Schlüssel schreibt, Zeile für Zeile: eigene Dateien unter `~/.ssh/config.d/`
und `~/.config/keybund/`, dazu eine `Include`-Zeile in `~/.ssh/config` und eine in `~/.gitconfig`, nach einer
Sicherungskopie.

[Was Keybund schreibt](../generated-files.md)
</div>
<div class="showcase-shot" markdown>
![Generierte Konfiguration eines Schlüssels: seine gitconfig mit user, sshCommand und Signierung](../screenshot-config-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Generierte Konfiguration eines Schlüssels: seine gitconfig mit user, sshCommand und Signierung](../screenshot-config.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature" markdown>
<div markdown>
<span class="showcase-kicker">Doctor</span>

## Findet die typischen Fallen { #finds-the-classic-traps }

Ein verirrtes `IdentityFile` unter `Host *`, `GIT_SSH_COMMAND` in deiner `.bashrc`, ein `Include` an der
falschen Stelle, falsche Rechte, der Agent: alles geprüft, mit Korrektur per Klick.

[Fehlersuche](../troubleshooting.md)
</div>
<div class="showcase-shot" markdown>
![Doctor: das Include steht nicht am Anfang von ~/.ssh/config, mit Knopf zum Beheben; alle anderen Prüfungen in Ordnung](../screenshot-doctor-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Doctor: das Include steht nicht am Anfang von ~/.ssh/config, mit Knopf zum Beheben; alle anderen Prüfungen in Ordnung](../screenshot-doctor.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-feature showcase-feature--flip" markdown>
<div markdown>
<span class="showcase-kicker">Übernehmen</span>

## Deine ~/.ssh/config mit einem Klick { #your-sshconfig-in-one-click }

Vorhandene `Host`-Blöcke mit eigenem Schlüssel werden zu Schlüsseln in Keybund; die Schlüsseldateien bleiben,
wo sie sind, und die alten Einträge werden auf Wunsch nach einer Sicherungskopie entfernt.

[Vorhandenes übernehmen](../getting-started.md#taking-over-an-existing-setup)
</div>
<div class="showcase-shot" markdown>
![Eine vorhandene ~/.ssh/config übernehmen: zwei Schlüssel gefunden, mit Name und optionalem Git-Ordner](../screenshot-import-light.png#only-light){ width="1920" height="1200" loading="lazy" }
![Eine vorhandene ~/.ssh/config übernehmen: zwei Schlüssel gefunden, mit Name und optionalem Git-Ordner](../screenshot-import.png#only-dark){ width="1920" height="1200" loading="lazy" }
</div>
</div>

<div class="showcase-center" markdown>

<span class="showcase-kicker">Typische Einrichtungen</span>

## Gemacht für mehr als einen Schlüssel { #made-for-more-than-one-key }

</div>

<div class="showcase-cards" markdown>
<div markdown>
**Zwei GitHub-Konten**

Privat und Arbeit auf einem Rechner, nach Ordner oder per Alias, mit der normalen URL `git@github.com:…`.
[Anleitung](../guides.md#two-github-accounts-on-one-computer)
</div>
<div markdown>
**Eine Identität je Kunde**

Schlüssel und E-Mail des Kunden in dessen Ordner; ist das Projekt vorbei, archivierst du alles.
[Anleitung](../guides.md#a-different-git-e-mail-per-client)
</div>
<div markdown>
**Server und NAS**

`ssh nas`, `scp`, `rsync` und `sftp://nas` in Dolphin benutzen den richtigen Schlüssel; „Schlüssel hinzufügen“
arbeitet wie `ssh-copy-id`. [Anleitung](../guides.md#a-server-a-nas-or-a-raspberry-pi)
</div>
<div markdown>
**Signierte Commits**

Signiere je Ordner mit dem SSH-Schlüssel, mit einer Allowed-Signers-Datei zur lokalen Prüfung.
[Anleitung](../guides.md#signing-commits-with-your-ssh-key)
</div>
</div>

<div class="showcase-center" markdown>

## Und warum Keybund? { #and-why-keybund }

<p class="showcase-claim">Es schreibt die Konfiguration, die du von Hand schreiben würdest, und hält sich dann heraus.</p>

</div>

<div class="showcase-cards showcase-cards--sechs" markdown>
<div markdown>
**Läuft ohne Keybund**

Standard-Konfiguration von OpenSSH und Git: Schließ Keybund oder entfern es, alles funktioniert weiter.
</div>
<div markdown>
**Deine Config bleibt deine**

Je eine Include-Zeile in `~/.ssh/config` und `~/.gitconfig`; `keybund uninstall` nimmt alles zurück.
</div>
<div markdown>
**Sicher von Haus aus**

Private Schlüssel werden nie gelesen, Host-Schlüssel per Fingerabdruck bestätigt. [Sicherheit](../security.md)
</div>
<div markdown>
**Kein eigenes Netzwerk**

Kein Konto, kein Token, keine Cloud; „Schlüssel hinzufügen“ öffnet die Seite des Anbieters im Browser.
</div>
<div markdown>
**App und Kommandozeile**

Alles auch als `keybund …`, skriptbar mit `--yes` und Exit-Codes. [Kommandozeile](../command-line.md)
</div>
<div markdown>
**Open Source**

GPL-3.0, Englisch und Deutsch, hell und dunkel. [Entwicklung](../development.md)
</div>
</div>

<div class="showcase-hero" markdown>

## Deine Schlüssel. <span class="showcase-akzent">Immer der richtige.</span> { #your-keys-always-the-right-one }

<p class="showcase-claim">AppImage und .deb für Linux, eine .dmg für macOS und die Kommandozeile als einzelne
Datei aus dem neuesten Release:</p>

```sh
chmod +x Keybund_*_amd64.AppImage && ./Keybund_*_amd64.AppImage
```

[Installieren](../installation.md){ .md-button .md-button--primary } [Neueste Version](https://github.com/firsttris/keybund/releases/latest){ .md-button }

</div>
