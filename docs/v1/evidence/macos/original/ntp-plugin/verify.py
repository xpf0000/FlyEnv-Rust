"""Check the offline NTP Server reference captures without launching any application."""
import hashlib
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
states = """
service-stopped service-running usage-ipv4 usage-ipv6 usage-unavailable version-static
config-unavailable config-source config-real config-modes config-upstream-off config-invalid-port
config-offset config-offset-source config-frozen config-invalid-json log-service log-start-error
""".split()
receipts = [json.loads(line) for line in (shots/'receipts.jsonl').read_text().splitlines()]
layouts = [json.loads(line) for line in (shots/'layout.jsonl').read_text().splitlines()]
hashes = {name: digest for digest, name in (line.split() for line in (shots/'sha256.txt').read_text().splitlines())}
assert len(receipts) == 2 and len(layouts) == len(hashes) == len(states)*2
assert len(set(hashes.values())) == len(hashes)
assert set(hashes) == {p.name for p in shots.glob('*.png')}

for lang,width,theme,aside in [('en',1200,'light',280),('zh',900,'dark',45)]:
    receipt, = [r for r in receipts if r['lang'] == lang]
    assert (receipt['width'],receipt['theme'],receipt['states']) == (width,theme,states)
    assert not receipt['errors'] and receipt['requests'] == ['getSettings']*3 + ['initConfig']*2
    assert receipt['watchers'] == receipt['closed']
    assert [Path(p).name for p in receipt['watchers']] == ['ntp.log','ntp-start-error.log','ntp-start-error.log']
    assert receipt['offset']['clock'] == {'mode':'offset','offsetSeconds':-7200}
    assert receipt['frozen']['clock'] == {'mode':'frozen','frozenTime':'2030-02-01T04:00:00.000Z'}
    for state in states:
        name = f'original-{lang}-{width}-{theme}-ntp-plugin-{state}'
        layout, = [r for r in layouts if r['name'] == name]
        assert layout['viewport'][:2] == [width,800]
        image = shots / (name+'.png')
        data = image.read_bytes()
        assert data[:8] == b'\x89PNG\r\n\x1a\n'
        assert struct.unpack('>II',data[16:24]) == (width,800)
        assert hashlib.sha256(data).hexdigest() == hashes[image.name]

        def boxes(cls):
            return [b for b in layout['boxes'] if cls in b['name'].split()]

        assert boxes('aside')[0]['width'] == aside
        if state.startswith('usage-'):
            assert boxes('el-dialog')[0]['width'] == 560
            values = [b['text'] for b in boxes('dd')]
            assert values == {'usage-ipv4':['127.0.0.1','12300'], 'usage-ipv6':['::1','12300'],
                              'usage-unavailable':[]}[state]
        if state == 'version-static':
            assert len(boxes('el-table-v2__row')) == 2
        if state in {'config-real','config-modes','config-invalid-port'}:
            assert len(boxes('el-card')) == 7
        if state in {'config-offset','config-frozen','config-upstream-off'}:
            assert len(boxes('el-card')) == 6
        if state == 'config-offset':
            assert len(boxes('el-input-number')) == 1
        if state in {'config-invalid-json','config-unavailable','config-invalid-port'}:
            assert len(boxes('el-alert')) == 1
        if state in {'config-source','config-offset-source','log-service','log-start-error'}:
            assert len(boxes('monaco-editor')) == 1
    print(lang, len(states), 'window states verified')
