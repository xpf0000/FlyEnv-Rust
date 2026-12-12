import snapshots from "./bun-deno-snapshots.json"
export default snapshots[new URLSearchParams(location.search).get("module")]
