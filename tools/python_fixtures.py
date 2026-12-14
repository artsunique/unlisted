"""Writes fdb-core/tests/fixtures/python_letters.json: letters the Python tool writes for fixed test profiles.
The Rust tests compare fdb-core's letters against these, character for character.

    python3 -I tools/python_fixtures.py /path/to/f-ck_data_brokers/src

Only reads the Python package. FDB_HOME points at a throwaway folder, so nothing in ~/.fuck_data_brokers is touched.
"""

import json
import os
import sys
import tempfile
from pathlib import Path

src = Path(sys.argv[1] if len(sys.argv) > 1 else '../f-ck_data_brokers-main/src').resolve()
sys.path.insert(0, str(src))
os.environ['FDB_HOME'] = tempfile.mkdtemp(prefix='fdb-fixtures-')
from fuck_data_brokers import clock, outbound, person, registry, templates  # noqa: E402

NOW = 1_800_000_000  # 2027-01-15, fixed so reminders are reproducible
clock.now = lambda: NOW

PROFILES = {
    'gdpr_basic': dict(name='Max  Mustermann', email='max@example.com', city='Berlin', region='', country='Germany', place='eu'),
    'gdpr_umlaut': dict(name='Jürgen Müller', email='juergen@example.de', city='München', region='Bayern', country='Deutschland', place='eu'),
    'gdpr_reply_only': dict(name='Max Mustermann', email='optout@example.com', city='Berlin', region='', country='Germany', place='eu', email2='max@example.com, old@example.org', reply_only=True),
    'gdpr_alias': dict(name='Max Mustermann', email='max@example.com', city='', region='', country='', place='eu', alias_domain='@OptOut.Example.com'),
    'ccpa': dict(name='Jane Doe', email='jane@example.com', city='Los Angeles', region='CA', country='USA', place='california'),
    'uk': dict(name='Jane Doe', email='jane@example.co.uk', city='Leeds', region='', country='UK', place='uk'),
    'generic': dict(name='Alex Example', email='alex@example.net', city='', region='', country='', place='other'),
}
BROKER = {'name': 'Acme Data, Inc.', 'email': 'privacy@acme.example'}
APP = {'name': 'Example Social', 'email': 'dpo@social.example'}
REF = 'req-0000abcd'

cases = []
for pid, fields in PROFILES.items():
    state = {}
    profile = person.set_profile(state, fields.pop('name'), fields.pop('email'), fields.pop('city'), fields.pop('region'), fields.pop('country'), fields.pop('place'), **fields)
    law = person.law_of(state)
    mine = person.for_broker(profile, BROKER)
    subject, body = templates.first_letter(mine, BROKER, law, REF)
    cases.append({'id': pid + '/first', 'profile': profile, 'law': law, 'kind': 'first', 'subject': subject, 'body': body,
                  'sender': mine['email'], 'eml': bytes(outbound.make_email(mine, BROKER['email'], subject, body, '8bit')).decode('utf-8')})
    for everything in (False, True):
        subject, body = templates.first_letter(person.for_broker(profile, APP), APP, law, REF, everything)
        cases.append({'id': pid + '/app_' + ('all' if everything else 'keep'), 'profile': profile, 'law': law, 'kind': 'app_all' if everything else 'app_keep', 'subject': subject, 'body': body})
    cases.append({'id': pid + '/form', 'profile': profile, 'law': law, 'kind': 'form', 'subject': '', 'body': templates.form_text(profile, law, REF)})
    for state_name in ('sent', 'acknowledged'):
        request = {'ref': REF, 'subject': subject, 'sent_at': NOW - 40 * clock.DAY - 3600, 'state': state_name}
        rs, rb = templates.reminder_letter(profile, BROKER, law, request)
        cases.append({'id': pid + '/reminder_' + state_name, 'profile': profile, 'law': law, 'kind': 'reminder', 'request': request, 'now': NOW, 'subject': rs, 'body': rb})

listed = registry.usable(json.loads(registry.BUNDLED_LIST.read_text(encoding='utf-8'))['brokers'])
usable = {'count': len(listed), 'with_email': sum(1 for b in listed.values() if b['email']),
          'emails': {k: b['email'] for k, b in sorted(listed.items())}}

target = Path(__file__).resolve().parent.parent / 'fdb-core' / 'tests' / 'fixtures' / 'python_letters.json'
target.write_text(json.dumps({'now': NOW, 'ref': REF, 'broker': BROKER, 'app': APP, 'cases': cases, 'usable': usable}, indent=1, ensure_ascii=False) + '\n', encoding='utf-8')
print('wrote', target, len(cases), 'cases')
