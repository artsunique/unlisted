# Unlisted

**Ask data brokers to delete your data, from your own Mac, in your own name.**

[Deutsch](README.de.md)

Unlisted is a small desktop app (Rust + Tauri 2) that writes GDPR, CCPA and other privacy-law requests to data
brokers and sends them from your own mailbox. It is a Rust port of the Python tool
[fuck_data_brokers](https://github.com/gary23w/f-ck_data_brokers): same broker lists, same letters, character for
character.

> **Status: early prototype.** Writing and sending letters works. Reading replies, reminders and form-only brokers
> are not ported yet (see [TODO](#todo)). macOS only so far, not signed.

## How it differs from Incogni, DeleteMe, Optery …

Same goal, different way there:

| | Paid removal services | Unlisted |
|---|---|---|
| Who sends the request | the service, as your authorised agent | you, from your own mailbox |
| Where your data lives | on their servers | only on your Mac |
| Cost | subscription | free, MIT licence |
| What you see | a dashboard | every letter, before it goes out |
| Follow-ups and replies | automatic | still manual in this version |

## What it does

- **Profile:** name, email addresses and where you live. Nothing more: no street address, no date of birth, no ID.
  Optional: a fresh "reply only" mailbox and a catch-all domain (one sender address per broker).
- **The right law:** 23 places of residence (EU/EEA, UK, Switzerland, California, New Jersey and other US states, Canada, Japan, India,
  Brazil, Türkiye, …). Each letter quotes the law of where you live and sets the deadline that law gives.
- **Brokers:** 962 brokers that can be written to, from the official data broker registries of California, Oregon
  and Texas plus reviewed brokers from Europe and other regions. Filter by region and name, skip any of them.
- **20 letters a run:** only brokers with an email address that may hold people from where you live, never one
  twice, platforms (social networks etc.) only when you name them.
- **Read before sending:** every letter in full, plus an `.eml` draft per letter.
- **Send:**
  - over SMTP with an app password (Gmail, iCloud and Yahoo are detected from your address, any other server can be
    entered), up to 20 per run, each send saved the moment it goes, so nothing is sent twice after an interruption;
  - or without a password, from a local send page that opens each letter in your mail app.
- **App password** in the macOS keychain, only if you ask for it, and only after the server has accepted it.
- **German and English** interface, light and dark mode, built-in how-to, FAQ and credits.

Your data is stored in `~/Library/Application Support/Unlisted` (or wherever `UNLISTED_HOME` points), readable only
by your user account. There is no server and no tracking.

## Build and run

Needs Rust (stable) and the Tauri CLI:

```bash
cargo install tauri-cli --version "^2" --locked
```

```bash
cd fdb-app && cargo tauri dev
```

Try it with a throw-away data folder:

```bash
cd fdb-app && UNLISTED_HOME=/tmp/unlisted-test cargo tauri dev
```

Build a `.app` (unsigned): `cargo tauri build`, result in `target/release/bundle/macos/Unlisted.app`.

## Tests

```bash
cargo test
```

- `fdb-core/tests/python_parity.rs`: 42 letters (GDPR, GDPR with non-ASCII names, reply-only, catch-all domain,
  CCPA, UK, generic; first letter, platform variants, form text, reminders) are identical to the Python tool's
  output, and the broker list matches the Python tool's address by address.
- `fdb-core/tests/flow.rs`: who gets a letter, state transitions, bounce → form, saving with backup and file
  permissions, damaged files, the file lock, 20 per run, sending through a fake server (each mail saved at once,
  provider limits stop the run, nothing twice).

To regenerate the comparison data after the Python tool changes (reads it, writes nothing there):

```bash
python3 -I tools/gen_laws.py /path/to/f-ck_data_brokers/src && python3 -I tools/python_fixtures.py /path/to/f-ck_data_brokers/src
```

The broker lists in `fdb-core/data/` are copied by hand from the Python project's `src/fuck_data_brokers/data/`.

## Layout

```
├─ fdb-core/            the core, no UI
│  ├─ data/             brokers.json, more_brokers.json (embedded)
│  ├─ src/              profile, laws, letter templates, broker list, state, storage, tracker, outbox, SMTP
│  └─ tests/            parity with the Python tool, flows, storage, sending
├─ fdb-app/
│  ├─ ui/               index.html, app.js, i18n.js (DE/EN), style.css, fonts/
│  └─ src-tauri/        Tauri 2 commands on top of fdb-core
└─ tools/               generators for the law texts and the parity fixtures, design tokens
```

## TODO

- [ ] Read and classify replies (acknowledged, ID demanded, "use our form", done, no record, refused, bounced)
- [ ] Fetch replies over IMAP, answer letters, final notice
- [ ] Reminders after the deadline, automatic runs
- [ ] Form-only brokers: form page and form checks
- [ ] Live update of the broker registries, adding brokers by hand
- [ ] Turning work-contact brokers on and off, platform overview with "delete everything"
- [ ] Import requests from the Python tool's `state.json`
- [ ] Signing and notarisation, app icon, final bundle id
- [ ] Translate core messages (e.g. SMTP errors) into German
- [ ] Windows and Linux builds

## Not legal advice

The letters quote the laws as the original project's contributors read them. In a real dispute, ask a consumer
advice centre or a lawyer.

## Credits

- [fuck_data_brokers](https://github.com/gary23w/f-ck_data_brokers) by The fuck_data_brokers contributors (MIT):
  letters, law texts, broker lists and workflow.
- Broker registries: California Privacy Protection Agency, Oregon Division of Financial Regulation, Texas Secretary
  of State.
- Design: Arts Unique Design Tokens, based on Adobe Spectrum 2. Typeface: Source Sans 3 by Paul D. Hunt for Adobe,
  SIL Open Font License 1.1 (`fdb-app/ui/fonts/OFL.txt`).
- Built with Tauri, lettre, keyring, serde, regex, getrandom and urlencoding.

## Licence

MIT, see [LICENSE](LICENSE). The original project's licence is kept in [LICENSE-ORIGINAL](LICENSE-ORIGINAL).
