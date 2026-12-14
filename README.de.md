# Unlisted: Löschanfragen an Datenhändler, als Mac-App (Prototyp)

[English](README.md)

„Unlisted“ (Ordner `fdb-rust`) ist ein Rust-Nachbau des Python-Werkzeugs [fuck_data_brokers](https://github.com/gary23w/f-ck_data_brokers) mit grafischer Oberfläche (Tauri 2).
Das Python-Werkzeug bleibt das produktive Werkzeug. Dieser Prototyp nutzt dieselben Broker-Listen und schreibt
dieselben Briefe, Zeichen für Zeichen.

**Getrennte Daten:** Die App speichert in `~/Library/Application Support/Unlisted` (oder in `UNLISTED_HOME`), nie in `~/.fuck_data_brokers`. Ein Ordner `~/.fdb_rust` aus der ersten Version wird beim Start einmal dorthin verschoben.
Was das Python-Werkzeug verschickt hat, weiß die App also nicht. Wer in beiden Werkzeugen dieselben Broker anschreibt,
schickt doppelt. Die App kann `state.json` des Python-Werkzeugs zwar lesen (gleiches Format, unbekannte Felder bleiben
erhalten), ist aber absichtlich nicht darauf eingestellt.

## Aufbau

```
fdb-rust/
├─ Cargo.toml              Workspace
├─ fdb-core/               Kern, ohne Oberfläche
│  ├─ data/                brokers.json, more_brokers.json (Kopie aus dem Python-Projekt, eingebettet)
│  ├─ src/
│  │  ├─ person.rs         Profil, Prüfung, Absender pro Broker, Reply-only        (person.py)
│  │  ├─ laws.rs           Orte → Gesetz, Fristen, Regionen                       (laws.py)
│  │  ├─ laws_data.rs      Gesetzestexte, generiert aus laws.py
│  │  ├─ templates.rs      Erstbrief, Formulartext, Erinnerung, letzte Mahnung   (templates.py)
│  │  ├─ brokers.rs        Liste per serde lesen, eine Firma = ein Eintrag       (registry.usable)
│  │  ├─ state.rs          Profil, Broker, Anfragen mit Zuständen, Log           (records.py)
│  │  ├─ storage.rs        state.json, .bak, Dateisperre, Rechte 600/700         (storage.py)
│  │  ├─ tracker.rs        Briefe schreiben, als gesendet markieren, Status      (tracker.py, roster.py)
│  │  ├─ outbox.rs         .eml-Entwürfe und send.html                           (outbound.py, pages.py)
│  │  └─ mailer.rs         SMTP mit lettre, Schlüsselbund mit keyring            (outbound.py)
│  └─ tests/               Vergleich mit Python, Abläufe, Speichern, Versand
├─ fdb-app/
│  ├─ ui/                  index.html, app.js, i18n.js (DE/EN, Anleitung, FAQ, Credits), style.css, fonts/
│  └─ src-tauri/           Tauri-2-Befehle über fdb-core
└─ tools/
   ├─ gen_laws.py          erzeugt laws_data.rs aus laws.py
   └─ python_fixtures.py   erzeugt die Vergleichsbriefe aus dem Python-Werkzeug
```

## Starten

Einmalig: `cargo install tauri-cli --version "^2" --locked`

```bash
cd fdb-app && cargo tauri dev
```

Mit einem Wegwerf-Ordner statt des normalen Datenordners:

```bash
cd fdb-app && UNLISTED_HOME=/tmp/unlisted-test cargo tauri dev
```

Als `.app` bauen: `cargo tauri build` (ergibt `target/release/bundle/macos/Unlisted.app`, nicht signiert).

## Tests

```bash
 cargo test
```

- `tests/python_parity.rs`: 42 Briefe (GDPR, GDPR mit Umlauten, Reply-only, Catch-all-Domain, CCPA, UK, generisch;
  Erstbrief, Plattform-Varianten, Formulartext, Erinnerungen) gleich mit der Python-Ausgabe. Die Kopfzeilen der .eml
  werden ohne Zeilenumbruch verglichen. Die Broker-Liste stimmt Adresse für Adresse mit Pythons `registry.usable()`.
- `tests/flow.rs`: wer einen Brief bekommt (Wohnort, Region, ohne E-Mail, Plattformen), Zustandsübergänge,
  Bounce → Formular, Speichern mit Backup und Rechten, beschädigte Datei, Sperre, 20 pro Durchlauf, Versand mit
  Fake-Server (jede Mail sofort gespeichert, Anbieterlimit stoppt, nichts doppelt).

Vergleichsdaten neu erzeugen, wenn sich das Python-Werkzeug ändert (liest nur, schreibt nichts in dessen Ordner):

```bash
 python3 -I tools/gen_laws.py /pfad/zu/f-ck_data_brokers/src && python3 -I tools/python_fixtures.py /pfad/zu/f-ck_data_brokers/src
```

Die Broker-Listen in `fdb-core/data/` werden dafür von Hand aus `src/fuck_data_brokers/data/` kopiert.

## Was portiert ist

- Profil mit derselben Prüfung wie `setup` (Name, Adressen, zweite Adressen, Reply-only, Catch-all-Domain, Wohnort).
  Ändern sich die Angaben, werden ungesendete Briefe neu geschrieben.
- Alle 23 Wohnorte und Gesetzestexte, Fristen nach `laws.DEADLINE_DAYS`, Aufsichtsbehörden (für die letzte Mahnung).
- Broker-Liste aus `brokers.json` und den Korrekturen in `more_brokers.json` (`dead`, `found`, `left_out`, `same_as`).
- „20 Briefe schreiben“ mit denselben Regeln wie `letters`: nur mit E-Mail, nur für den eigenen Wohnort (`only`),
  keine übersprungenen, keine Firmenkontakt-Händler ohne Zustimmung, Plattformen nur auf Namen, nach 180 Tagen erneut.
  Zusätzlich ein Regionsfilter.
- `.eml`-Entwürfe im Ordner `outbox/` und die Sendeseite `send.html` mit mailto-, Gmail- und Kopier-Knöpfen.
- SMTP-Versand mit lettre: Gmail, iCloud und Yahoo werden an der Adresse erkannt, eigener Server, Port und Benutzer
  sind möglich, Port 465 mit TLS, sonst STARTTLS, Outlook.com wird wie im Original abgelehnt. 20 pro Durchlauf,
  2 Sekunden Abstand, jede Mail sofort gespeichert, Anbieterlimit oder 4xx-Fehler stoppt, eine tote Adresse wird
  zur Formular-Anfrage. Message-ID mit der Domain des Absenders, EHLO mit `localhost`.
- App-Passwort im macOS-Schlüsselbund (Dienst `Unlisted SMTP`), nur wenn das Häkchen gesetzt ist, und erst nachdem
  der Server es angenommen hat. Es lässt sich in der App wieder löschen.
- Übersicht wie `status` und `list`, Brief ansehen mit Verlauf, Broker überspringen.

## Oberfläche

- **Theme:** Arts Unique Spectrum 2, Werte aus `tools/tokens.json` und `tools/tokens.dark.json` 
  als CSS-Variablen in `fdb-app/ui/style.css`. Hell ist Standard, Dunkel folgt der macOS-Einstellung.
  Schrift Source Sans 3 (SIL OFL, Lizenztext in `fdb-app/ui/fonts/OFL.txt`).
- **Sprachen:** Deutsch und Englisch, Umschalter oben rechts, Wahl bleibt gespeichert. Ohne Wahl gilt die Systemsprache.
  Alle Texte stehen in `fdb-app/ui/i18n.js`. Fehler aus dem Backend kommen als Codes (`E_…`) und werden dort übersetzt.
  Meldungen aus `fdb-core` sowie die Briefe selbst bleiben Englisch, wie im Original.
- **Hilfe:** Anleitung, FAQ (u. a. Vergleich mit Incogni & Co.) und Credits im Reiter „Hilfe“.

## Was fehlt (TODO)

- [ ] Antworten lesen und einordnen (`replies.py`): Eingangsbestätigung, Ausweisforderung, „nutze unser Formular“,
      erledigt, nichts gefunden, Ablehnung, Bounce
- [ ] IMAP-Postfach abholen (`inbound.py`), dazu Antwortbriefe (`ANSWERS`) und die letzte Mahnung im Ablauf
- [ ] Erinnerungen nach Fristablauf automatisch schreiben (`chase`) und der Befehl `auto`
- [ ] Formular-Broker: Formularseite (`forms.html`), Formularprüfung (`formcheck.py`), `noid`
- [ ] Persona (`persona.py`), MCP-Server (`mcp_server.py`)
- [ ] Live-Abruf des kalifornischen Registers und Aktualisierung (`update-list`), Einträge von Hand hinzufügen (`add`)
- [ ] Firmenkontakt-Händler an- und abschalten (`business`), Plattform-Übersicht mit „alles löschen“ (`apps`)
- [ ] Bei einem abgelehnten Empfänger mit Bcc an sich selbst unterscheidet lettre nicht pro Empfänger: dann zählt die
      ganze Mail als Bounce (nur relevant mit Catch-all-Domain)
- [ ] Übernahme von Anfragen aus dem Python-Werkzeug (Import aus `~/.fuck_data_brokers/state.json`)
- [ ] Signieren und Notarisieren der .app
- [ ] Bundle-ID (`com.artsunique.unlisted` ist ein Platzhalter) und App-Icon
- [ ] Meldungen aus `fdb-core` (z. B. SMTP-Fehler) ins Deutsche übersetzen

## Lizenz

MIT. Texte, Listen und Logik stammen aus fuck_data_brokers (MIT, siehe `LICENSE-ORIGINAL`); siehe `LICENSE`.
