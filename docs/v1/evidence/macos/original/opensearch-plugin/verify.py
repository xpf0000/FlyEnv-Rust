"""Check the pinned OpenSearch renderer capture without an Electron install."""
from hashlib import sha256
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
states = """
service-stopped service-running dashboard-opening dashboard-installing dashboard-starting
dashboard-browser-error dashboard-dev-required service-busy version-brew version-loading
version-empty config-yaml config-jvm config-log4j config-common config-running dev-applying
dev-on-restart dev-off-restart tls-incomplete tls-rejected tls-generating tls-success tls-result
config-updated log-service log-empty initial-uninstalled initial-no-brew
""".split()
receipts = [json.loads(row) for row in (shots / 'receipts.jsonl').read_text().splitlines()]
layouts = [json.loads(row) for row in (shots / 'layout.jsonl').read_text().splitlines()]
checksums = {name: digest for digest, name in (
    row.split() for row in (shots / 'sha256.txt').read_text().splitlines())}
assert len(receipts) == 2 and len(layouts) == len(checksums) == 2 * len(states)
assert len(set(checksums.values())) == len(checksums)
assert set(checksums) == {image.name for image in shots.glob('*.png')}

for lang, width, theme, aside in [('en', 1200, 'light', 280), ('zh', 900, 'dark', 45)]:
    receipt, = [r for r in receipts if r['lang'] == lang]
    assert (receipt['width'], receipt['theme'], receipt['states']) == (width, theme, states)
    assert receipt['flag'] == 'opensearch' and not receipt['errors']
    assert receipt['restartCanceled'] == ['cancel'] and receipt['restarts'] == 1
    assert receipt['watchers'] == receipt['closed'] == ['/opt/homebrew/var/log/opensearch/local-search.log']
    assert receipt['dialogs'] == [{'properties': ['openFile']}] * 3
    assert receipt['external'][:3] == ['http://127.0.0.1:5601'] * 2 + ['https://opensearch.org/downloads/']
    assert len(receipt['external']) == 4 and '/libexec/config/flyenv-tls/' in receipt['external'][3]
    assert receipt['afterRemount'] == receipt['beforeRemount'] + 'plugins.security.ssl.http.enabled: true\n'
    assert all(not entry['installed'] and not entry['brew'][0]['installed'] for entry in receipt['initial'].values())
    assert [next(iter(p.values())) for p in receipt['persisted']] == [False, True, False]
    calls = receipt['requests']
    assert receipt['detached'] == [f"{r['method']}-{i}" for i, r in enumerate(calls)]
    assert all(r['channel'] == 'app-fork:opensearch' for r in calls)
    assert [r['method'] for r in calls[:5]] == ['prepareDashboards', 'openDashboards'] * 2 + ['prepareDashboards']
    assert all(r['args'][0]['pid'] == 4123 for r in calls[:5])
    assert calls[1]['args'][1] == calls[3]['args'][1] == 'demo-generation'
    assert [r['args'][1] for r in calls if r['method'] == 'applyDevMode'] == [True, False]
    tls = [r['args'] for r in calls if r['method'] == 'configureLocalTLS']
    assert len(tls) == 2 and tls[0] == tls[1] and not tls[0][0]['run']
    assert tls[0][1] == {'caCert': '/fixture/rootCA.pem', 'caKey': '/fixture/rootCA-key.pem'}
    for state in states:
        name = f'original-{lang}-{width}-{theme}-opensearch-{state}'
        data = (shots / (name + '.png')).read_bytes()
        assert data[:8] == b'\x89PNG\r\n\x1a\n'
        assert struct.unpack('>II', data[16:24]) == (width, 800)
        assert sha256(data).hexdigest() == checksums[name + '.png']
        layout, = [r for r in layouts if r['name'] == name]
        assert layout['viewport'][:2] == [width, 800]

        def boxes(cls):
            return [b for b in layout['boxes'] if cls in b['name'].split()]

        assert boxes('aside')[0]['width'] == aside
        if state.startswith(('version-', 'initial-')):
            assert [r['text'] for r in boxes('el-radio-button')][-1:] == ['Homebrew']
            assert len(boxes('el-table__row')) == int(state in ('version-brew', 'initial-uninstalled'))
            assert len(boxes('el-radio-button')) == 5
        prompts = {
            'dashboard-opening': ('Opening OpenSearch Dashboards…', '正在打开 OpenSearch Dashboards…'),
            'dashboard-installing': ('Installing OpenSearch Dashboards…', '正在安装 OpenSearch Dashboards…'),
            'dashboard-starting': ('Starting OpenSearch Dashboards…', '正在启动 OpenSearch Dashboards…'),
        }
        if state in prompts:
            assert boxes('el-popper')[0]['text'] == prompts[state][lang == 'zh']
        if state in {'config-running', 'dev-applying', 'tls-incomplete', 'tls-generating'}:
            assert boxes('self-start')[0]['disabled']
        if state in {'tls-success', 'tls-result'}:
            assert len(boxes('self-start')) == 2
        if state.endswith('-restart'):
            assert len(boxes('el-message-box')) == 1
        if state in {'config-yaml', 'config-jvm', 'config-log4j', 'config-updated', 'log-empty', 'log-service'}:
            assert len(boxes('monaco-editor')) == 1
    print(lang, len(states), 'OpenSearch renderer states verified')
