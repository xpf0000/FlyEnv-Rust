"""Check the offline command shortcut reference captures without launching any application."""
import hashlib
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
states = """
load-error empty folder-new folder-required folder folder-edit save-error command-new command-required
command command-edit catalog command-delete folder-delete commands-scrolled folders-scrolled
commands-reordered folders-reordered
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
    assert not receipt['errors'] and receipt['reads'] == 2
    assert receipt['writes'] == 10 and receipt['failedWrites'] == 1
    orchard, atlas = receipt['beforeReorder']['folders']
    assert orchard['name'] == 'Orchard' and atlas['name'] == 'Atlas'
    assert len(orchard['commands']) == 5 and not atlas['commands']
    assert receipt['catalog']['folders'] == [atlas, dict(orchard, commands=orchard['commands'][::-1])]
    for state in states:
        name = f'original-{lang}-{width}-{theme}-command-shortcuts-{state}'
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
        if state in {'folder-new','folder-required','folder-edit','save-error'}:
            assert boxes('el-dialog')[0]['width'] == 560
        if state in {'command-new','command-required','command-edit'}:
            assert boxes('el-dialog')[0]['width'] == 640
        if state.endswith('-required'):
            assert len(boxes('el-form-item__error')) == 2
        if state.endswith('-delete'):
            assert len(boxes('el-message-box')) == 1
        if state == 'catalog':
            first, second = boxes('command-shortcuts-card')
            assert first['height'] == second['height'] == 432
            assert first['x'] == second['x'] == aside + 14
            assert (first['y'],second['y']) == (100,548)
            assert boxes('el-scrollbar')[0]['height'] == 248
            assert len(boxes('command-shortcuts-folder-drag-handle')) == 2
            assert len(boxes('command-shortcuts-command-drag-handle')) == 5
    print(lang, len(states), 'window states verified')
