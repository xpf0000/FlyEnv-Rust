import { mount } from "nsh"
import { Window } from "nsh/desktop"
import { Markdown } from "../../src/components/UI/Markdown"

mount(() => <Window id="main">
  <Markdown testID="list-document" source={"- Parent\n  - Child\n\n7. Numbered\n\n- [ ] To do\n- [x] Complete"} />
</Window>)
