import { mount } from "nsh"
import { Window } from "nsh/desktop"
import { QueryParameter } from "../../src/modules/Tools/Converter"

mount(() => <Window id="main">
  <QueryParameter parameter={{ name: "key 你好/&", value: "value+  ✓" }} />
  <QueryParameter parameter={{ name: "empty", value: "" }} />
</Window>)
