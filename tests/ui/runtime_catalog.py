"""Locate a row in SDKMAN's virtualized table without a non-product search control."""
import json


def reveal_candidate(candidate, identifier):
    row = json.dumps(f"id:sdkman-{candidate}-row-{identifier}")
    table = json.dumps(f"id:sdkman-{candidate}-catalog")
    return (f"await app.waitFor({table},{{timeout:32000}})\n"
            f"for(let i=0; i<120 && !app.count({row}); i++){{"
            f"await app.scroll({table}, 355); await app.wait(90) }}\n"
            f"await app.waitFor({row})\n")
