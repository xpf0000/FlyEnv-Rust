"""Pinned Tools renderer with fixture file responses and the original AsyncComponent lifecycle."""
from pathlib import Path
from importlib import import_module
import shutil
from unittest.mock import patch

if __name__ == '__main__':
    here = Path(__file__).resolve().parent
    original = here.parents[3] / 'FlyEnv'
    output = Path('docs/v1/evidence/macos/system-env/original')
    copy = shutil.copyfile

    def adapt(src, dst, **kwargs):
        result = copy(src, dst, **kwargs)
        if Path(dst).name == 'vite.proof.mjs':
            (dst.parent / "closed-windows.mjs").write_text("export default {}")
            dst.write_text(dst.read_text().replace('alias: [', 'alias: [{find: "./Index.win.vue", replacement: resolve("closed-windows.mjs")},{find: "@/core/VueExtend", replacement: resolve("fixture-adapters.mjs")},'))
        if Path(dst).name == 'fixture-adapters.mjs':
            with Path(dst).open('a') as f:
                f.write("""
import {createApp} from 'vue'
import ElementPlus from 'element-plus'
import Icon from './src/render/components/VueSvgIcon/use.vue'
export function VueExtend(component, props) {
  const app = createApp(component,props)
  app.use(ElementPlus)
  app.component('YbIcon',Icon)
  app.config.globalProperties.$t = I18nT
  return app
}
""")
        return result

    with patch.object(shutil, 'copyfile', adapt):
        import_module('tools-rsa-probe').capture(original, output.resolve(), tool='system-env')
