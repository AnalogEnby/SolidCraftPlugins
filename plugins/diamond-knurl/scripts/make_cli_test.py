#!/usr/bin/env python3
"""Build host-test cases from the real host's model.faces response."""
import json
import pathlib
import sys

results_path = pathlib.Path(sys.argv[1])
design_name = sys.argv[2]
tests_dir = pathlib.Path(sys.argv[3])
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
if len(cylinders) != 2:
    raise SystemExit(f"Expected outer and inner cylindrical faces, found {len(cylinders)}")

def radius(face):
    return float(face["cylinder"]["radius"])

outer = max(cylinders, key=radius)
inner = min(cylinders, key=radius)
if abs(radius(outer) - 10.0) > 1e-6 or abs(radius(inner) - 6.0) > 1e-6:
    raise SystemExit(f"Unexpected test cylinder radii: {[radius(face) for face in cylinders]}")

def selection(face, point):
    return {
        "type": "face",
        "body": "Knurl target",
        "index": face["index"],
        "point": point
    }

def write_case(name, case):
    tests_dir.mkdir(parents=True, exist_ok=True)
    (tests_dir / name).write_text(json.dumps(case, indent=2) + "\n", encoding="utf-8")

write_case("external-cylinder.json", {
    "entry": "generate",
    "description": "Create a diamond-knurl mesh sleeve on an external cylindrical face.",
    "design": design_name,
    "params": {"faces": [selection(outer, [10, 0, 10])]},
    "expect": {
        "reply": {
            "result": {
                "generated": True,
                "body": "Knurl target",
                "radius_mm": 10,
                "length_mm": 20,
                "mesh_path": "mesh/diamond-knurl.obj"
            }
        },
        "model": {"body_count": 1},
        "files": ["mesh/diamond-knurl.obj"]
    }
})

write_case("reject-internal-bore.json", {
    "entry": "generate",
    "description": "Refuse an internal cylindrical face rather than inserting a hidden sleeve.",
    "design": design_name,
    "params": {"faces": [selection(inner, [6, 0, 10])]},
    "expect": {
        "error": "invalid_input",
        "message": "Only external cylindrical faces are supported.",
        "model": {"body_count": 1}
    }
})

write_case("insert-mesh.json", {
    "entry": "insert",
    "description": "Import a valid pre-generated OBJ from the approved mesh folder.",
    "design": design_name,
    "grants": {
        "command_groups": ["file"],
        "folders": [{"name": "mesh", "read": True, "write": True, "from": "mesh"}]
    },
    "expect": {
        "reply": {"result": {"inserted": True}},
        "model": {"body_count": 2}
    }
})
