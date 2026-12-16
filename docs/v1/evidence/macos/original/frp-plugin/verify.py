"""Verify both FRP window references entirely offline."""
import hashlib
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
client = """
proxies-loading proxies-empty proxies-list proxy-edit-https proxy-add proxy-required
proxy-types proxy-udp proxy-http proxy-https proxy-tcpmux proxy-restart-failed proxy-delete
profiles-loading profiles-list profile-note profile-add profile-filled profile-delete config-office
""".split()
states = {}
for flag in ['frpc', 'frps']:
    states[flag] = ['service-stopped', 'service-running']
    if flag == 'frps':
        states[flag] += ['dashboard-opening', 'dashboard-disabled']
    states[flag] += ['service-busy', 'version-static']
    if flag == 'frpc':
        states[flag] += client
    states[flag] += ['config-error', 'config-source', 'log-service', 'log-empty']

receipts = [json.loads(line) for line in (shots/'receipts.jsonl').read_text().splitlines()]
layouts = [json.loads(line) for line in (shots/'layout.jsonl').read_text().splitlines()]
hashes = {name: digest for digest, name in (line.split() for line in (shots/'sha256.txt').read_text().splitlines())}
assert len(receipts) == 4 and len(layouts) == len(hashes) == sum(map(len,states.values()))*2
assert len(set(hashes.values())) == len(hashes)
assert set(hashes) == {p.name for p in shots.glob('*.png')}


def verify(lang, width, theme, aside, flag):
    receipt, = [r for r in receipts if r['lang'] == lang and r['flag'] == flag]
    assert (receipt['width'],receipt['theme'],receipt['states']) == (width,theme,states[flag])
    assert not receipt['errors']
    assert receipt['watchers'] == receipt['closed']
    assert [Path(p).name for p in receipt['watchers']] == [flag+'.log']
    assert all(Path(p).name in [flag+'.log',flag+'.toml','office.toml'] for p in receipt['reads'])
    calls = receipt['requests']
    assert receipt['detached'] == [f"{r['method']}-{i}" for i,r in enumerate(calls)]
    if flag == 'frpc':
        assert [c['method'] for c in calls] == """
        getProxies getProxies dialog dialog addProxy getProxies addProxy getProxies
        removeProxy getProxies listConfigs setConfigNote listConfigs createConfig listConfigs
        deleteConfig listConfigs listConfigs listConfigs listConfigs
        """.split()
        for c,ext in zip(calls[2:4], [['crt','pem','cer','cert'],['key','pem']]):
            action, options = c['args']
            assert action == 'showOpenDialog' and options['properties'] == ['openFile','showHiddenFiles']
            assert options['filters'][0]['extensions'] == ext
            assert options['defaultPath'] == '/fixture/docs.'+ext[0]
        assert calls[4]['args'][1]['name'] == ''
        active, proxy = calls[6]['args']
        assert active == 'frpc.toml'
        assert proxy == dict(name='demo',type='tcpmux',localIP='127.0.0.1',localPort=8080,remotePort=0,
                             customDomains=['demo.example.test','api.example.test'],crtPath='',keyPath='',
                             multiplexer='httpconnect')
        assert calls[8]['args'] == [active,'demo'] and receipt['restarts'] == 1
        assert calls[11]['args'] == [active,'  Local  ']
        assert calls[13]['args'] == ['staging','QA']
        assert calls[15]['args'] == ['staging.toml']
        assert 'serverPort = 7000' in receipt['source'] and '# Office' not in receipt['source']
    else:
        assert [c['method'] for c in calls] == ['getDashboard','shell','getDashboard','initConfig','initConfig']
        assert calls[1]['args'] == ['openExternal','http://127.0.0.1:7500']
        assert 'bindPort = 7000' in receipt['source']

    for state in states[flag]:
        name = f'original-{lang}-{width}-{theme}-{flag}-{state}'
        layout, = [r for r in layouts if r['name'] == name]
        assert layout['viewport'][:2] == [width,800]
        image = shots / (name+'.png')
        data = image.read_bytes()
        assert data[:8] == b'\x89PNG\r\n\x1a\n'
        assert struct.unpack('>II',data[16:24]) == (width,800)
        assert hashlib.sha256(data).hexdigest() == hashes[image.name]

        def boxes(cls):
            return [b for b in layout['boxes'] if cls in b['name'].split()]

        messages = [b['text'] for b in layout['boxes'] if b['name'].startswith('message_')]
        assert boxes('aside')[0]['width'] == aside
        if state == 'version-static':
            assert len(boxes('el-table-v2__row')) == 2
        if state.endswith('-loading'):
            assert len(boxes('el-loading-mask')) == 1
        if state in {'proxy-delete','profile-delete'}:
            assert boxes('el-message-box')[0]['width'] == 420
        if state in {'proxy-add','proxy-edit-https','proxy-types','proxy-required','proxy-udp',
                     'proxy-http','proxy-https','proxy-tcpmux','profile-add','profile-filled'}:
            drawer, = boxes('el-drawer')
            assert drawer['width'] == 500 and drawer['x'] == width-500
        if state == 'proxy-types':
            assert len(boxes('el-select-dropdown__item')) == 5
        if state in {'proxy-edit-https','proxy-https'}:
            assert len(boxes('path-choose')) == 2
        if state == 'proxy-restart-failed':
            assert len(messages) == 2 and len(boxes('el-table__row')) == 4
            assert messages[0] == ('Proxy saved.' if lang == 'en' else '已保存代理')
            assert messages[1].startswith('Could not apply' if lang == 'en' else '服务未能应用变更')
        if state == 'dashboard-disabled':
            assert messages[0] == '配置中未启用 frps 管理面板'
        if state == 'config-error':
            assert boxes('el-alert') and not boxes('monaco-editor')
        if state.startswith('log-') or state in {'config-source','config-office'}:
            assert len(boxes('monaco-editor')) == 1
    print(lang, flag, len(states[flag]), 'window states verified')


for language in [('en',1200,'light',280),('zh',900,'dark',45)]:
    for module in states:
        verify(*language,module)
