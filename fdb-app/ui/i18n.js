// German and English texts. The letters to brokers stay in English (or the law's own language), as in the original:
// they go to companies all over the world.
const I18N = {
  de: {
    tagline: 'Löschanfragen an Datenhändler',
    'law.gdpr': 'die DSGVO', 'law.uk_gdpr': 'die UK-DSGVO', 'law.fadp': 'das Schweizer DSG', 'law.ccpa': 'den CCPA', 'law.policy': 'die Datenschutzerklärung des Brokers',
    'nav.overview': 'Übersicht', 'nav.setup': 'Profil', 'nav.brokers': 'Broker', 'nav.letters': 'Briefe', 'nav.send': 'Senden', 'nav.help': 'Hilfe',
    'overview.eyebrow': 'Stand', 'overview.title': 'Deine Daten zurückholen',
    'overview.byState': 'Anfragen nach Stand',
    'overview.note': 'Ein gesendeter Brief ist noch keine Löschung. Erledigt ist eine Anfrage erst, wenn der Broker es bestätigt.',
    'overview.home': 'Deine Daten liegen nur auf diesem Mac:',
    'overview.hello': (o) => `${o.name}, deine Briefe berufen sich auf ${o.law}. Broker haben ${o.days} Tage Zeit zu antworten.`,
    'overview.noProfile': 'Noch kein Profil. Fang unter „Profil“ an, danach schreibst du unter „Broker“ die ersten 20 Briefe.',
    'stat.brokers': 'Broker in der Liste', 'stat.withEmail': 'davon mit E-Mail', 'stat.requests': 'Anfragen', 'stat.waiting': 'warten auf Versand', 'stat.overdue': 'Frist überschritten',
    'overview.none': 'Noch keine Anfragen.',
    'setup.eyebrow': 'Schritt 1', 'setup.title': 'Wer bist du?',
    'setup.lead': 'Nur so viel, wie ein Broker braucht, um dich zu finden. Keine Straße, kein Geburtsdatum, kein Ausweis.',
    'setup.name': 'Vollständiger Name', 'setup.email': 'E-Mail-Adresse', 'setup.emailHint': 'Hierhin kommen die Antworten, und von hier wird gesendet.',
    'setup.email2': 'Weitere Adressen, die Broker haben könnten', 'setup.email2Hint': 'Optional, mehrere durch Komma getrennt.',
    'setup.replyOnly': 'Die erste Adresse ist neu und nur für diese Anfragen da',
    'setup.alias': 'Eigene Catch-all-Domain', 'setup.aliasHint': 'Optional. Jeder Broker bekommt dann eine eigene Absenderadresse, z. B. acme@optout.example.com.',
    'setup.city': 'Ort', 'setup.region': 'Region / Bundesland', 'setup.country': 'Land',
    'setup.place': 'Wo du lebst', 'setup.placeHint': 'Bestimmt das Gesetz, auf das sich die Briefe berufen, und die Frist.',
    'setup.save': 'Speichern', 'setup.saved': 'Gespeichert.', 'setup.rewritten': (n) => ` ${n} ungesendete Briefe wurden mit den neuen Angaben neu geschrieben.`,
    'brokers.eyebrow': 'Schritt 2', 'brokers.title': 'Broker auswählen', 'brokers.search': 'Name enthält …', 'brokers.write': '20 Briefe schreiben',
    'brokers.count': (t, s) => `${t} Broker` + (t > s ? `, die ersten ${s} angezeigt` : ''),
    'brokers.written': (n) => `${n} Briefe geschrieben. Ansehen unter „Briefe“, verschicken unter „Senden“.`,
    'brokers.business': 'Firmenkontakte', 'brokers.notForYou': 'nicht für deinen Wohnort', 'brokers.skip': 'Überspringen', 'brokers.unskip': 'Zurückholen',
    'col.name': 'Name', 'col.contact': 'Kontakt', 'col.region': 'Region', 'col.state': 'Stand', 'col.ref': 'Referenz', 'col.company': 'Firma', 'col.sent': 'Gesendet', 'col.due': 'Frist',
    'letters.eyebrow': 'Schritt 3', 'letters.title': 'Briefe ansehen', 'letters.search': 'Firma enthält …', 'letters.outbox': 'Entwurfsordner öffnen',
    'letters.pick': 'Einen Brief links anklicken.', 'letters.none': 'Noch keine Briefe. Unter „Broker“ die ersten 20 schreiben.',
    'letters.from': 'Von', 'letters.to': 'An', 'letters.subject': 'Betreff', 'letters.state': 'Stand', 'letters.draft': 'Entwurf', 'letters.log': 'Verlauf',
    'send.eyebrow': 'Schritt 4', 'send.title': 'Senden',
    'send.waiting': (n) => n === 1 ? '1 Brief wartet auf Versand.' : `${n} Briefe warten auf Versand.`,
    'send.smtpTitle': 'Über dein Postfach',
    'send.smtpLead': 'Bis zu 20 pro Durchlauf, alle 2 Sekunden einer. Jeder Versand wird sofort gespeichert, nach einem Abbruch geht nichts doppelt raus. Gmail, iCloud und Yahoo werden an der Adresse erkannt. Outlook.com nimmt keine App-Passwörter.',
    'send.host': 'Server', 'send.port': 'Port', 'send.user': 'Benutzer',
    'send.password': 'App-Passwort', 'send.passwordPh': 'leer = aus dem Schlüsselbund', 'send.remember': 'Im macOS-Schlüsselbund speichern',
    'send.now': 'Jetzt senden', 'send.sending': 'Sende …', 'send.forget': 'Gespeichertes Passwort löschen', 'send.forgotten': 'Passwort aus dem Schlüsselbund gelöscht.',
    'send.resolved': (r) => `Verbindet mit ${r.host}:${r.port} als ${r.user}.`, 'send.saved': ' Ein App-Passwort liegt im Schlüsselbund.',
    'send.report': (r) => `Gesendet: ${r.sent.length}\nAdresse existiert nicht: ${r.bounced.length}`,
    'send.done': (n) => `${n} gesendet. Die Frist läuft.`, 'send.nothing': 'Nichts gesendet.',
    'send.pageTitle': 'Ohne Passwort', 'send.pageLead': 'Die Sendeseite öffnet jeden Brief per Klick in deinem Mailprogramm. Danach hier als gesendet markieren, damit die Frist läuft.',
    'send.openPage': 'Sendeseite öffnen', 'send.markAll': 'Alle wartenden als gesendet markieren',
    'send.confirmMark': (n) => `${n} Briefe als gesendet markieren? Nur, wenn du sie wirklich über die Sendeseite verschickt hast.`,
    'send.marked': (n) => `${n} als gesendet markiert.`, 'send.nothingWaiting': 'Nichts wartet.', 'send.opened': 'Geöffnet: ',
    'help.eyebrow': 'Hilfe', 'help.title': 'So funktioniert es', 'help.howto': 'Anleitung', 'help.faq': 'Fragen', 'help.credits': 'Credits',
    'region.Africa': 'Afrika', 'region.Asia': 'Asien', 'region.Europe': 'Europa', 'region.North America': 'Nordamerika', 'region.Oceania': 'Ozeanien',
    'region.South America': 'Südamerika', 'region.Region unspecified': 'Ohne Region', 'region.All brokers': 'Alle Broker',
    'state.draft': 'Brief geschrieben, nicht gesendet', 'state.form': 'Formular nötig', 'state.id_wall': 'Formular verlangt Ausweis', 'state.sent': 'Gesendet, wartet',
    'state.acknowledged': 'Eingang bestätigt', 'state.answered': 'Ausrede beantwortet', 'state.refused': 'Zweimal abgelehnt', 'state.bounced': 'Adresse existiert nicht',
    'state.done': 'Gelöscht (laut Broker)', 'state.no_record': 'Nichts gespeichert', 'state.skipped': 'Übersprungen',
    E_NO_NEW_LETTERS: 'Keine neuen Briefe: Alle passenden Broker wurden schon angeschrieben, haben keine E-Mail-Adresse oder gelten nicht für deinen Wohnort.',
    E_NEED_PROFILE: 'Bitte zuerst das Profil ausfüllen.', E_NO_PASSWORD: 'Kein App-Passwort eingegeben und keins im Schlüsselbund gespeichert.', E_UNKNOWN_REF: 'Unbekannte Referenz.',

    howto: `
<ol class="steps">
  <li><h3>Profil ausfüllen</h3><p>Name, E-Mail-Adresse und Wohnort. Der Wohnort bestimmt das Gesetz: in der EU die DSGVO (Art. 17 Löschung, Art. 21 Widerspruch), in Kalifornien der CCPA, in der Schweiz das DSG und so weiter. Ort und Land helfen dem Broker, dich von Namensvettern zu unterscheiden. Mehr braucht es nicht.</p></li>
  <li><h3>Eigenes Postfach anlegen (empfohlen)</h3><p>Ein neues, kostenloses Postfach nur für diese Anfragen hält die Antworten aus deinem normalen Posteingang heraus. Trag es als erste Adresse ein, setz das Häkchen „neu und nur für diese Anfragen“ und gib deine bekannte Adresse als weitere Adresse an. Dann suchen die Broker nach der bekannten Adresse, ohne die neue in ihre Akten zu übernehmen.</p></li>
  <li><h3>Briefe schreiben</h3><p>Unter „Broker“ eine Region wählen und auf „20 Briefe schreiben“ klicken. Die App nimmt nur Broker mit E-Mail-Adresse, die Menschen von deinem Wohnort führen können, und keinen zweimal. Plattformen wie soziale Netzwerke schreibt sie nur an, wenn du den Namen ins Suchfeld tippst.</p></li>
  <li><h3>Prüfen</h3><p>Unter „Briefe“ siehst du jeden Brief vollständig, so wie er rausgeht. Jeder Brief liegt außerdem als .eml-Datei im Entwurfsordner.</p></li>
  <li><h3>Senden</h3><p>Entweder über dein Postfach mit einem <strong>App-Passwort</strong> (bei Gmail und iCloud in den Kontoeinstellungen unter Sicherheit, Zwei-Faktor-Anmeldung muss an sein), bis zu 20 pro Durchlauf. Oder ohne Passwort über die Sendeseite, Brief für Brief aus deinem Mailprogramm, und danach als gesendet markieren.</p></li>
  <li><h3>Abwarten und dranbleiben</h3><p>Ab dem Versand läuft die Frist, unter der DSGVO ein Monat. Antworten landen in deinem Postfach. Viele bestätigen nur den Eingang, manche verlangen einen Ausweis: Den musst du nicht schicken. Das Auswerten der Antworten kommt in eine spätere Version; bis dahin hilft das Python-Werkzeug.</p></li>
  <li><h3>Nächste 20</h3><p>Neue Mailkonten dürfen oft nur ein paar Dutzend Mails pro Stunde senden. Lieber 20 am Tag als alle auf einmal.</p></li>
</ol>`,

    faq: `
<details open><summary>Ist das nicht dasselbe wie Incogni, DeleteMe oder Optery?</summary>
<p>Das Ziel ist dasselbe: Datenhändler sollen deine Daten löschen und nicht mehr verkaufen. Der Weg ist ein anderer.</p>
<ul>
  <li><strong>Bezahldienste</strong> handeln als dein Bevollmächtigter. Du gibst ihnen deine Daten, sie schreiben in deinem Namen, wiederholen die Anfragen regelmäßig und kümmern sich um die Antworten. Das kostet ein Abo, und ein weiteres Unternehmen kennt deine Daten.</li>
  <li><strong>Unlisted</strong> läuft nur auf deinem Mac. Die Briefe gehen aus deinem eigenen Postfach, in deinem Namen, ohne Vollmacht und ohne Konto bei einem Dritten. Es kostet nichts, und du siehst jeden Brief, bevor er rausgeht.</li>
  <li><strong>Der Preis dafür</strong>: Du klickst selbst auf Senden und liest die Antworten. Wiederholungen und Mahnungen sind in dieser Version noch Handarbeit.</li>
</ul></details>
<details><summary>Welche Daten bekommen die Broker?</summary><p>Genau das, was im Brief steht: dein Name, deine E-Mail-Adressen und, wenn angegeben, Ort, Region und Land. Keine Anschrift, kein Geburtsdatum, keine Ausweiskopie. Jeder Brief bittet ausdrücklich, die Angaben nur für diese Anfrage zu verwenden.</p></details>
<details><summary>Warum sind die Briefe auf Englisch?</summary><p>Die meisten Broker sitzen in den USA oder arbeiten international, und Englisch wird überall gelesen. Die Briefe zitieren das Gesetz deines Wohnorts wörtlich. Für die Türkei steht der Antrag zuerst auf Türkisch, weil das Gesetz es so verlangt.</p></details>
<details><summary>Woher kommt die Liste der Broker?</summary><p>Aus den amtlichen Registern für Datenhändler in Kalifornien, Oregon und Texas, ergänzt um geprüfte Broker aus Europa und anderen Regionen. Jede Adresse wurde auf den Seiten der Firma selbst nachgelesen; tote Adressen sind aussortiert.</p></details>
<details><summary>Ein Broker will meinen Ausweis. Muss ich ihn schicken?</summary><p>In der Regel nicht. Unter der DSGVO darf ein Unternehmen zusätzliche Angaben nur bei begründeten Zweifeln an deiner Identität verlangen (Art. 12 Abs. 6), und eine Ausweiskopie ist dafür selten verhältnismäßig. In Kalifornien darf ein Opt-out vom Verkauf gar nicht von einer Prüfung abhängig gemacht werden. Antworte, dass du keinen Ausweis schickst, und bitte darum, auf Grundlage der vorhandenen Angaben zu handeln, mindestens aber Verkauf und Veröffentlichung zu stoppen.</p></details>
<details><summary>Was passiert, wenn ein Broker nicht antwortet?</summary><p>Nach Ablauf der Frist schickst du eine Erinnerung. Bleibt es dabei, kannst du dich bei der Aufsichtsbehörde beschweren, in Deutschland beim Datenschutzbeauftragten deines Bundeslands. Den Brief und das Datum hast du in der App als Beleg.</p></details>
<details><summary>Ist mein App-Passwort sicher?</summary><p>Es wird nur gespeichert, wenn du das Häkchen setzt, und dann im macOS-Schlüsselbund, nicht in einer Datei. Die Verbindung zum Mailserver ist immer verschlüsselt. Ein App-Passwort lässt sich jederzeit in deinem Mailkonto widerrufen, ohne dass sich dein normales Passwort ändert.</p></details>
<details><summary>Wo liegen meine Daten?</summary><p>Nur auf diesem Mac, im Ordner, der unter „Übersicht“ steht, lesbar nur für dein Benutzerkonto. Es gibt keinen Server und keine Statistik.</p></details>
<details><summary>Verträgt sich die App mit dem Python-Werkzeug?</summary><p>Beide nutzen dieselben Listen und schreiben dieselben Briefe, speichern aber getrennt. Wer in beiden dieselben Broker anschreibt, schickt doppelt. Nimm für einen Broker immer dasselbe Werkzeug.</p></details>
<details><summary>Ist das Rechtsberatung?</summary><p>Nein. Die Briefe zitieren die Gesetze so, wie sie die Mitwirkenden des Originalprojekts gelesen haben. Bei einem echten Streit hilft eine Verbraucherzentrale oder ein Anwalt.</p></details>`,

    credits: `
<h2>Grundlage</h2>
<ul>
  <li><strong>fuck_data_brokers</strong> von The fuck_data_brokers contributors, MIT-Lizenz. Briefe, Gesetzestexte, Broker-Listen und Abläufe stammen aus diesem Projekt. <a href="https://github.com/gary23w/f-ck_data_brokers" data-external>github.com/gary23w/f-ck_data_brokers</a></li>
  <li>Broker-Register: California Privacy Protection Agency, Oregon Division of Financial Regulation, Texas Secretary of State.</li>
</ul>
<h2>Gestaltung</h2>
<ul>
  <li>Theme: Arts Unique Design Tokens v1.0, auf Grundlage von Adobe Spectrum 2.</li>
  <li>Schrift: Source Sans 3 von Paul D. Hunt für Adobe, SIL Open Font License 1.1.</li>
</ul>
<h2>Technik</h2>
<ul>
  <li>Tauri 2 (MIT/Apache-2.0), lettre (MIT), keyring (MIT/Apache-2.0), serde und serde_json (MIT/Apache-2.0), regex (MIT/Apache-2.0), getrandom (MIT/Apache-2.0), urlencoding (MIT).</li>
</ul>
<h2>Lizenz</h2>
<p>Unlisted ist freie Software unter der MIT-Lizenz. Keine Gewähr: Die App ersetzt keine Rechtsberatung.</p>`,
  },

  en: {
    tagline: 'Deletion requests to data brokers',
    'law.gdpr': 'the GDPR', 'law.uk_gdpr': 'the UK GDPR', 'law.fadp': 'the Swiss FADP', 'law.ccpa': 'the CCPA', 'law.policy': "the broker's own privacy policy",
    'nav.overview': 'Overview', 'nav.setup': 'Profile', 'nav.brokers': 'Brokers', 'nav.letters': 'Letters', 'nav.send': 'Send', 'nav.help': 'Help',
    'overview.eyebrow': 'Status', 'overview.title': 'Take your data back',
    'overview.byState': 'Requests by status',
    'overview.note': 'A sent letter is not a deletion. A request is done only when the broker says so.',
    'overview.home': 'Your data stays on this Mac:',
    'overview.hello': (o) => `${o.name}, your letters rely on ${o.law}. Brokers have ${o.days} days to answer.`,
    'overview.noProfile': 'No profile yet. Start under “Profile”, then write your first 20 letters under “Brokers”.',
    'stat.brokers': 'brokers on the list', 'stat.withEmail': 'with an email address', 'stat.requests': 'requests', 'stat.waiting': 'waiting to be sent', 'stat.overdue': 'past their deadline',
    'overview.none': 'No requests yet.',
    'setup.eyebrow': 'Step 1', 'setup.title': 'Who are you?',
    'setup.lead': 'Only what a broker needs to find you. No street address, no date of birth, no ID.',
    'setup.name': 'Full legal name', 'setup.email': 'Email address', 'setup.emailHint': 'Replies come here, and letters are sent from here.',
    'setup.email2': 'Other addresses brokers may have', 'setup.email2Hint': 'Optional, separated by commas.',
    'setup.replyOnly': 'The first address is new and only for these requests',
    'setup.alias': 'Your own catch-all domain', 'setup.aliasHint': 'Optional. Each broker is then written from an address of its own, such as acme@optout.example.com.',
    'setup.city': 'Town or city', 'setup.region': 'Region / state', 'setup.country': 'Country',
    'setup.place': 'Where you live', 'setup.placeHint': 'Decides which law the letters quote and how long brokers get.',
    'setup.save': 'Save', 'setup.saved': 'Saved.', 'setup.rewritten': (n) => ` ${n} unsent letters were written again with your new details.`,
    'brokers.eyebrow': 'Step 2', 'brokers.title': 'Choose brokers', 'brokers.search': 'Name contains …', 'brokers.write': 'Write 20 letters',
    'brokers.count': (t, s) => `${t} brokers` + (t > s ? `, showing the first ${s}` : ''),
    'brokers.written': (n) => `${n} letters written. Read them under “Letters”, send them under “Send”.`,
    'brokers.business': 'work contacts', 'brokers.notForYou': 'not for where you live', 'brokers.skip': 'Skip', 'brokers.unskip': 'Bring back',
    'col.name': 'Name', 'col.contact': 'Contact', 'col.region': 'Region', 'col.state': 'Status', 'col.ref': 'Reference', 'col.company': 'Company', 'col.sent': 'Sent', 'col.due': 'Deadline',
    'letters.eyebrow': 'Step 3', 'letters.title': 'Read your letters', 'letters.search': 'Company contains …', 'letters.outbox': 'Open drafts folder',
    'letters.pick': 'Click a letter on the left.', 'letters.none': 'No letters yet. Write the first 20 under “Brokers”.',
    'letters.from': 'From', 'letters.to': 'To', 'letters.subject': 'Subject', 'letters.state': 'Status', 'letters.draft': 'Draft', 'letters.log': 'History',
    'send.eyebrow': 'Step 4', 'send.title': 'Send',
    'send.waiting': (n) => n === 1 ? '1 letter is waiting to be sent.' : `${n} letters are waiting to be sent.`,
    'send.smtpTitle': 'Through your mailbox',
    'send.smtpLead': 'Up to 20 a run, one every 2 seconds. Each one is saved the moment it goes, so stopping half way never sends anything twice. Gmail, iCloud and Yahoo are recognised from your address. Outlook.com does not take app passwords.',
    'send.host': 'Server', 'send.port': 'Port', 'send.user': 'User name',
    'send.password': 'App password', 'send.passwordPh': 'empty = from the keychain', 'send.remember': 'Save in the macOS keychain',
    'send.now': 'Send now', 'send.sending': 'Sending …', 'send.forget': 'Delete saved password', 'send.forgotten': 'Password deleted from the keychain.',
    'send.resolved': (r) => `Connects to ${r.host}:${r.port} as ${r.user}.`, 'send.saved': ' An app password is in the keychain.',
    'send.report': (r) => `Sent: ${r.sent.length}\nAddress does not exist: ${r.bounced.length}`,
    'send.done': (n) => `${n} sent. The clock is running.`, 'send.nothing': 'Nothing was sent.',
    'send.pageTitle': 'Without a password', 'send.pageLead': 'The send page opens each letter in your mail app with one click. Then mark them as sent here, so the clock starts.',
    'send.openPage': 'Open send page', 'send.markAll': 'Mark all waiting as sent',
    'send.confirmMark': (n) => `Mark ${n} letters as sent? Only if you really sent them from the send page.`,
    'send.marked': (n) => `${n} marked as sent.`, 'send.nothingWaiting': 'Nothing is waiting.', 'send.opened': 'Opened: ',
    'help.eyebrow': 'Help', 'help.title': 'How it works', 'help.howto': 'How-to', 'help.faq': 'FAQ', 'help.credits': 'Credits',
    'region.Africa': 'Africa', 'region.Asia': 'Asia', 'region.Europe': 'Europe', 'region.North America': 'North America', 'region.Oceania': 'Oceania',
    'region.South America': 'South America', 'region.Region unspecified': 'No region given', 'region.All brokers': 'All brokers',
    'state.draft': 'written, not sent', 'state.form': 'needs their form', 'state.id_wall': 'their form demands ID', 'state.sent': 'sent, waiting',
    'state.acknowledged': 'they said “received”', 'state.answered': 'you answered their excuse', 'state.refused': 'refused twice', 'state.bounced': 'address does not exist',
    'state.done': 'deleted (they say)', 'state.no_record': 'they hold nothing', 'state.skipped': 'skipped',
    E_NO_NEW_LETTERS: 'No new letters: every matching broker has been asked, has no email address, or does not hold people from where you live.',
    E_NEED_PROFILE: 'Fill in your profile first.', E_NO_PASSWORD: 'No app password typed and none saved in the keychain.', E_UNKNOWN_REF: 'Unknown reference.',

    howto: `
<ol class="steps">
  <li><h3>Fill in your profile</h3><p>Name, email address and where you live. Where you live decides the law: the GDPR in the EU (Article 17 erasure, Article 21 objection), the CCPA in California, the FADP in Switzerland and so on. Town and country help a broker tell you apart from people with the same name. Nothing more is needed.</p></li>
  <li><h3>Make a mailbox for this (recommended)</h3><p>A new free mailbox just for these requests keeps the replies out of your normal inbox. Enter it as the first address, tick “new and only for these requests”, and give your known address as the other address. Brokers then look for the known one without adding the new one to their records.</p></li>
  <li><h3>Write letters</h3><p>Under “Brokers”, pick a region and click “Write 20 letters”. The app takes only brokers with an email address that may hold people from where you live, and never one twice. Platforms such as social networks are written to only when you type their name in the search box.</p></li>
  <li><h3>Check</h3><p>Under “Letters” you see each letter in full, as it will go out. Each one is also an .eml file in the drafts folder.</p></li>
  <li><h3>Send</h3><p>Either through your mailbox with an <strong>app password</strong> (for Gmail and iCloud in the account's security settings; two-step sign-in must be on), up to 20 a run. Or without a password from the send page, one by one from your mail app, then mark them as sent.</p></li>
  <li><h3>Wait and follow up</h3><p>The deadline runs from when a letter goes out: one month under the GDPR. Replies arrive in your mailbox. Many only confirm receipt, some ask for ID: you do not have to send it. Reading replies comes in a later version; until then the Python tool does it.</p></li>
  <li><h3>The next 20</h3><p>New mail accounts may often send only a few dozen emails an hour. Better 20 a day than all at once.</p></li>
</ol>`,

    faq: `
<details open><summary>Isn't this the same as Incogni, DeleteMe or Optery?</summary>
<p>Same goal: data brokers should delete your data and stop selling it. A different way there.</p>
<ul>
  <li><strong>Paid services</strong> act as your authorised agent. You give them your details, they write on your behalf, repeat the requests regularly and deal with the replies. That costs a subscription, and one more company holds your data.</li>
  <li><strong>Unlisted</strong> runs only on your Mac. Letters go from your own mailbox, in your own name, with no authorisation and no account with anyone. It costs nothing, and you see every letter before it goes.</li>
  <li><strong>The trade-off</strong>: you press send yourself and read the replies. Repeats and reminders are still manual in this version.</li>
</ul></details>
<details><summary>What do brokers get?</summary><p>Exactly what the letter says: your name, your email addresses and, if you gave them, town, region and country. No street address, no date of birth, no copy of an ID. Every letter asks them to use these details for this request only.</p></details>
<details><summary>Why are the letters in English?</summary><p>Most brokers are in the US or work internationally, and English is read everywhere. The letters quote the law of where you live word for word. For Türkiye the request comes first in Turkish, because the law asks for it.</p></details>
<details><summary>Where does the broker list come from?</summary><p>From the official data broker registries of California, Oregon and Texas, plus reviewed brokers from Europe and other regions. Every address was read on the company's own pages; dead ones are left out.</p></details>
<details><summary>A broker wants my ID. Do I have to send it?</summary><p>Usually not. Under the GDPR a company may ask for more only when it has reasonable doubts about who you are (Article 12(6)), and a copy of an ID is rarely proportionate for that. In California an opt-out of sale may not be made to depend on verification at all. Answer that you will not send ID and ask them to act on the details they have, or at least to stop selling and publishing your data.</p></details>
<details><summary>What if a broker does not answer?</summary><p>Once the deadline has passed, send a reminder. If nothing happens, complain to your data protection authority. The app keeps the letter and its date as your record.</p></details>
<details><summary>Is my app password safe?</summary><p>It is saved only if you tick the box, and then in the macOS keychain, not in a file. The connection to the mail server is always encrypted. You can revoke an app password in your mail account at any time without changing your normal password.</p></details>
<details><summary>Where is my data?</summary><p>Only on this Mac, in the folder shown under “Overview”, readable only by your user account. There is no server and no tracking.</p></details>
<details><summary>Does it work alongside the Python tool?</summary><p>Both use the same lists and write the same letters, but keep separate records. Writing to the same broker from both sends it twice. Use one tool per broker.</p></details>
<details><summary>Is this legal advice?</summary><p>No. The letters quote the laws as the original project's contributors read them. In a real dispute, a consumer advice centre or a lawyer can help.</p></details>`,

    credits: `
<h2>Built on</h2>
<ul>
  <li><strong>fuck_data_brokers</strong> by The fuck_data_brokers contributors, MIT licence. The letters, law texts, broker lists and workflow come from this project. <a href="https://github.com/gary23w/f-ck_data_brokers" data-external>github.com/gary23w/f-ck_data_brokers</a></li>
  <li>Broker registries: California Privacy Protection Agency, Oregon Division of Financial Regulation, Texas Secretary of State.</li>
</ul>
<h2>Design</h2>
<ul>
  <li>Theme: Arts Unique Design Tokens v1.0, based on Adobe Spectrum 2.</li>
  <li>Typeface: Source Sans 3 by Paul D. Hunt for Adobe, SIL Open Font License 1.1.</li>
</ul>
<h2>Technology</h2>
<ul>
  <li>Tauri 2 (MIT/Apache-2.0), lettre (MIT), keyring (MIT/Apache-2.0), serde and serde_json (MIT/Apache-2.0), regex (MIT/Apache-2.0), getrandom (MIT/Apache-2.0), urlencoding (MIT).</li>
</ul>
<h2>Licence</h2>
<p>Unlisted is free software under the MIT licence. No warranty: the app is not legal advice.</p>`,
  },
};

let LANG = localStorage.getItem('lang') || ((navigator.language || 'de').toLowerCase().startsWith('de') ? 'de' : 'en');

/** A text by key; functions get the arguments. Unknown keys come back as they are (e.g. an English error from the core). */
function t(key, ...args) {
  const v = I18N[LANG][key] ?? I18N.en[key];
  if (v === undefined) return key;
  return typeof v === 'function' ? v(...args) : v;
}

function applyLang() {
  document.documentElement.lang = LANG;
  document.querySelectorAll('[data-i18n]').forEach((el) => (el.textContent = t(el.dataset.i18n)));
  document.querySelectorAll('[data-i18n-html]').forEach((el) => (el.innerHTML = t(el.dataset.i18nHtml)));
  document.querySelectorAll('[data-i18n-placeholder]').forEach((el) => (el.placeholder = t(el.dataset.i18nPlaceholder)));
  document.querySelectorAll('[data-lang]').forEach((b) => b.classList.toggle('on', b.dataset.lang === LANG));
}
