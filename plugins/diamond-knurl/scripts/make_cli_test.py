#!/usr/bin/env python3
"""Build a plugin-test case from the real host's model.faces response."""
import json
import pathlib
import sys

results_path = pathlib.Path(sys.argv[1])
design_name = sys.argv[2]
case_path = pathlib.Path(sys.argv[3])
payload = json.loads(results_path.read_text(encoding="utf-8"))
steps = payload.get("results", []) if isinstance(payload, dict) else payload

def result_of(step):
    if isinstance(step, dict) and isinstance(step.get("result"), dict):
        return step["result"]
    return step

face_rows = None
for step in reversed(steps):
    value = result_of(step)
    if isinstance(value, dict) and isinstance(value.get("faces"), list):
        face_rows = value["faces"]
        break
if face_rows is None:
    raise SystemExit(f"Could not find model.faces output in {results_path}")

cylinders = [face for face in face_rows if face.get("surface_type") == "cylinder"]
if len(cylinders) != 1:
    raise SystemExit(f"Expected exactly one cylindrical face, found {len(cylinders)}")

face = cylinders[0]
case = {
    "entry": "create",
    "description": "Create a diamond-knurl mesh sleeve on a real SolidCraft cylinder.",
    "design": design_name,
    "params": {
        "faces": [{
            "type": "face",
            "body": "Knurl target",
            "index": face["index"],
            "point": [10, 0, 10]
        }]
    },
    "expect": {
        "reply": {
            "result": {
                "created": True,
                "body": "Knurl target",
                "radius_mm": 10,
                "length_mm": 20
            }
        },
        "model": {"body_count": 2},
        "files": ["mesh/diamond-knurl.obj"]
    }
}
case_path.parent.mkdir(parents=True, exist_ok=True)
case_path.write_text(json.dumps(case, indent=2) + "\n", encoding="utf-8")
