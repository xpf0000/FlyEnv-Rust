"""Check the offline Kafka reference captures without launching any application."""
import hashlib
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
states = """
service-stopped java-menu java-selected service-running service-busy java-missing version-static
topics-no-version topics-no-java topics-empty topics-loading topics-list topic-create topic-required
topic-filled topic-created topic-delete topic-deleted-stale topic-deleted-refreshed topics-unavailable
config-source log-service log-start-error log-start-out log-empty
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
    assert not receipt['errors']
    assert receipt['watchers'] == receipt['closed']
    assert [Path(p).name for p in receipt['watchers']] == [
        'server.log', 'kafka-4.0.0-start-error.log', 'kafka-4.0.0-start-out.log']
    assert [Path(p).name for p in receipt['reads'][:2]] == ['server.properties'] * 2
    assert 'listeners=PLAINTEXT://127.0.0.1:9092' in receipt['properties']
    assert [next(iter(write.values()), {}).get('javaMajor') for write in receipt['writes']] == [21, 17, None, 21]
    calls = receipt['requests']
    assert [c['method'] for c in calls] == [
        'fetchTopics','fetchTopics','createTopic','fetchTopics','deleteTopic','fetchTopics','fetchTopics','initConfig']
    assert all(c['javaHome'] == '/fixture/jdk-21.0.4' for c in calls[:-1])
    assert calls[2]['args'] == ['order-items', 2] and calls[4]['args'] == ['billing.events']
    assert receipt['topics'] == ['events-archive','orders','order-items']
    for state in states:
        name = f'original-{lang}-{width}-{theme}-kafka-plugin-{state}'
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
        if state == 'java-menu':
            assert [b['text'] for b in boxes('el-select-dropdown__item')] == [
                'Java 21 · /fixture/jdk-21.0.4','Java 17 · /fixture/jdk-17.0.9']
        if state == 'java-selected':
            assert boxes('el-select')[0]['text'].startswith('Java 17')
        if state == 'java-missing':
            assert not boxes('el-select') and len(boxes('el-table__row')) == 1
        if state == 'version-static':
            assert len(boxes('el-table-v2__row')) == 2
        if state in {'topics-no-version','topics-no-java'}:
            assert len(boxes('el-empty')) == 1
        if state == 'topics-loading':
            assert len(boxes('el-loading-mask')) == 1
        if state in {'topic-create','topic-required','topic-filled'}:
            assert boxes('el-dialog')[0]['width'] == 420 and len(boxes('el-input-number')) == 1
        if state == 'topic-delete':
            assert boxes('el-message-box')[0]['width'] == 420
        rows = [b['text'].splitlines()[0] for b in boxes('el-table__row')]
        if state in {'topic-created','topic-delete','topic-deleted-stale'}:
            assert rows == ['billing.events', *receipt['topics']]
        if state in {'topic-deleted-refreshed','topics-unavailable'}:
            assert rows == receipt['topics']
        if state.startswith('log-') or state == 'config-source':
            assert len(boxes('monaco-editor')) == 1
    print(lang, len(states), 'window states verified')
