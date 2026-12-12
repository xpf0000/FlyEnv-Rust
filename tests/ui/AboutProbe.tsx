import { mount } from "nsh"
import { Window } from "nsh/desktop"
import About from "../../src/modules/Setup/About"

mount(() => <Window id="main"><About /></Window>)
