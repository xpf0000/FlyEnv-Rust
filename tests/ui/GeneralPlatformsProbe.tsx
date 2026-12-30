import { mount } from "nsh"
import { Window } from "nsh/desktop"
import { General } from "../../src/modules/Setup/General/Index"
import { settings } from "../../src/store/Preferences"

// Make a committed value distinct from the quick address. Keep the copy
// check inside the headless clipboard and never change the machine's proxy.
settings.set({
  ...settings(), proxy: { on: false, fastProxy: "other.invalid:3128", proxy: 'export http_proxy="http://proxy.invalid:8080"' },
})
mount(() => <Window id="main"><General /></Window>)
