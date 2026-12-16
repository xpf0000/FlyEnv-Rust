"""Validate pinned llama.cpp UI evidence without Electron or live inference."""
from hashlib import sha256
import json
from pathlib import Path
import struct
import sys

shots = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent / 'shots'
states = """
service-stopped service-running service-endpoint service-selector service-confirm-switch
version-stable version-remove version-loading version-prerelease
models-local models-delete models-skipped models-hub models-expanding models-files
models-downloading models-pinned models-empty settings-service settings-unsaved
settings-model settings-layers settings-projector settings-performance settings-chat
settings-invalid-json settings-speculation settings-sampling settings-preview settings-no-launch
settings-other-model settings-model-replaced logs-stderr logs-stdout
initial-uninstalled initial-no-models initial-no-settings
""".split()
receipts = [json.loads(row) for row in (shots/'receipts.jsonl').read_text().splitlines()]
layouts = [json.loads(row) for row in (shots/'layout.jsonl').read_text().splitlines()]
checksums = {name: digest for digest, name in (
    row.split() for row in (shots/'sha256.txt').read_text().splitlines())}
assert len(receipts) == 2 and len(layouts) == len(checksums) == 2 * len(states)
assert len(set(checksums.values())) == len(checksums)
assert set(checksums) == {image.name for image in shots.glob('*.png')}

for lang, width, theme, aside in [('en', 1200, 'light', 280), ('zh', 900, 'dark', 45)]:
    receipt, = [r for r in receipts if r['lang'] == lang]
    assert (receipt['width'], receipt['theme'], receipt['states']) == (width, theme, states)
    assert receipt['flag'] == 'llama-cpp' and not receipt['initial']['installed']
    assert receipt['installed'][0]['flag'] == 'metal'
    for sample in (receipt, receipt['initial']):
        assert not sample['errors']
        assert set(sample['detached']) == {f"{r['method']}-{i}" for i, r in enumerate(sample['requests'])}
        for request in sample['requests']:
            target = 'ollama' if request['method'] == 'pcReport' else 'llama-cpp'
            assert request['channel'] == 'app-fork:' + target
    logs = ['/private/tmp/flyenv-llama/server/llama-cpp/logs/llama-cpp-b10545-start-' +
            kind + '.log' for kind in ['error', 'out']]
    assert receipt['watchers'] == receipt['closed'] == receipt['reads'] == logs
    assert receipt['persisted'][0] == 'flyenv-llama-cpp-settings-v2'
    assert 'flyenv-llama-cpp-models' in receipt['persisted']
    calls = receipt['requests']
    assert [r['param'] for r in calls if r['method'] == 'fetchRuntimeVariants'] == ['stable', 'prerelease']
    assert [r['param'] for r in calls if r['method'] == 'searchHubModels'] == ['', 'absent']
    methods = [r['method'] for r in calls]
    assert methods.index('getHubModelFiles') < methods.index('downloadHubModelFile') < methods.index('cancelModelDownload')
    assert {'getRuntimeCapabilities', 'getRuntimeDevices', 'prepareModelLaunch'} <= set(methods)
    assert not {'removeRuntimeVariant', 'deleteLocalModel', 'createApiKeyFile'} & set(methods)
    for state in states:
        name = f'original-{lang}-{width}-{theme}-llama-cpp-{state}'
        data = (shots/(name + '.png')).read_bytes()
        assert data[:8] == b'\x89PNG\r\n\x1a\n'
        assert struct.unpack('>II', data[16:24]) == (width, 800)
        assert sha256(data).hexdigest() == checksums[name + '.png']
        layout, = [r for r in layouts if r['name'] == name]
        assert layout['viewport'][:2] == [width, 800]

        def boxes(cls):
            return [b for b in layout['boxes'] if cls in b['name'].split()]

        assert boxes('aside')[0]['width'] == aside
        labels = [r['text'] for r in boxes('el-radio-button')]
        assert labels[:5] == (['Service', 'Version Management', 'Models', 'Settings', 'Logs']
                              if lang == 'en' else ['服务', '版本管理', '模型', '设置', '日志'])
        if state.startswith('version-') or state == 'initial-uninstalled':
            assert len(labels) == 7
            assert len(boxes('el-table-v2__row')) == 2
        if state in ('service-confirm-switch', 'version-remove', 'models-delete', 'settings-unsaved'):
            assert len(boxes('el-message-box')) == 1
        if state == 'service-selector':
            assert len(boxes('el-select-dropdown__item')) == 2
        if state in ('models-downloading', 'models-pinned'):
            assert len(boxes('el-progress')) == 1
            assert len(boxes('el-table-v2__row')) == (5 if state == 'models-downloading' else 3)
        if state in ('models-skipped', 'settings-model-replaced'):
            assert boxes('el-alert')
        if state == 'settings-layers':
            choices = boxes('el-select-dropdown__item')
            assert [item['text'] for item in choices[1:3]] == ['auto', 'all']
            assert 'is-disabled' in choices[-1]['name']
        if state.startswith('logs-'):
            assert len(boxes('monaco-editor')) == 1 and labels[5:] == ['stdout', 'stderr']
        if state == 'initial-no-settings':
            assert boxes('el-empty')
    print(lang, len(states), 'llama.cpp renderer states verified')
