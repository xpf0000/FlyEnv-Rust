"""Offline review of Vue captures, their layout measurements and private request receipts."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
states = """
empty new required uncertain universe overview category detail edit advanced archive delete query
scopes project project-missing choose-project project-candidate reduced-motion webgl-lost connect http stdio connect-project
maintenance maintenance-details calls-empty calls call-detail refresh-partial refresh-error
""".split()
receipts = [json.loads(line) for line in (shots/'receipts.jsonl').read_text().splitlines()]
layouts = [json.loads(line) for line in (shots/'layout.jsonl').read_text().splitlines()]
hashes = {name: digest for digest, name in (line.split() for line in (shots/'sha256.txt').read_text().splitlines())}
assert len(receipts) == 2 and len(layouts) == len(hashes) == len(states)*2
assert len(set(hashes.values())) == len(hashes)
assert set(hashes) == {p.name for p in shots.glob('*.png')}

for lang,width,theme in [('en',1200,'light'),('zh',900,'dark')]:
    receipt, = [r for r in receipts if r['lang'] == lang]
    assert (receipt['width'],receipt['theme'],receipt['states']) == (width,theme,states)
    assert not receipt['listeners'] and not receipt['errors'] and receipt['write']=='replayed'
    count = Counter(method or channel for channel,method in receipt['requests'])
    assert set(count) == {'listProjects','universe','universeForProject','get','store',
                          'runtimeInfo','inspectRecovery','mcp:getConfig','mcp:status',
                          'mcp:getBridgePath','plugin:diagnostics'}
    assert count['store'] == 2 and count['get'] == 1 and count['plugin:diagnostics'] == 2
    for state in states:
        name = f'original-{lang}-{width}-{theme}-ai-memory-{state}'
        layout, = [r for r in layouts if r['name'] == name]
        assert layout['viewport'][:2] == [width,800]
        image = shots / (name+'.png')
        data = image.read_bytes()
        assert data[:8] == b'\x89PNG\r\n\x1a\n'
        assert struct.unpack('>II', data[16:24]) == (width,800)
        assert hashlib.sha256(data).hexdigest() == hashes[image.name]
        def boxes(cls):
            return [b for b in layout['boxes'] if cls in b['name'].split()]
        assert bool(boxes('fold')) == (width == 900)
        labels = ['Memories','Connect an agent','Maintenance','Call Records'] if lang=='en' else ['记忆管理','Agent 接入','维护','调用记录']
        assert [item['text'] for item in boxes('el-radio-button')] == labels
        active = (1 if state in {'connect','http','stdio','connect-project'} else
                  2 if state.startswith('maintenance') else 3 if state.startswith('call') else 0)
        assert [b['text'] for b in boxes('is-active') if 'el-radio-button' in b['name'].split()] == [labels[active]]
        if state in {'http','stdio'}:
            snippet, = boxes('generic-snippet')
            assert 0 <= snippet['y'] <= 800-snippet['height']
        if state == 'scopes':
            assert len(boxes('el-select-dropdown__item')) == 4
        if state == 'universe':
            assert len(boxes('memory-toolbar')) == 1
            assert len(boxes('universe-canvas-wrap')) == 1
            assert not boxes('universe-unavailable')
            assert boxes('el-select')[0]['width'] == 210
            for name in ('memory-search','memory-refresh','memory-new'):
                button, = boxes(name)
                assert (button['width'],button['height']) == (36,32)
        if state == 'webgl-lost':
            assert boxes('universe-unavailable')
        if state == 'uncertain':
            assert boxes('memory-save')[0]['disabled']
        if state == 'category':
            assert len(boxes('memory-item')) == 3
        if state == 'connect':
            assert len(boxes('client-option')) == 7
        if state == 'maintenance-details':
            assert len(boxes('project-path-row')) == 2
        if state == 'call-detail':
            assert len(boxes('memory-call-detail')) == 1
    print(lang, len(states), 'views,', len(receipt['requests']), 'simulated requests, all checks passed')
