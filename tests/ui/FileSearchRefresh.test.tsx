import { open, test } from "nsh/test"
import { checkConfigurationSearch, checkLogSearch } from "./FileSearchChecks"

test("configuration search switches to code and reload uses the document", async () => {
  const app = await open("./ConfigActionsReviewProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await checkConfigurationSearch(app)
})

test("log tools stay joined and disabled until a file exists", async () => {
  const app = await open("./LogReaderProbe.tsx", { platform: "macos", width: 800, height: 600 })
  await checkLogSearch(app)
})
