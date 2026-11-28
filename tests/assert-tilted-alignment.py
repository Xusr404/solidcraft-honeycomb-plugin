import json
import math
import sys

with open(sys.argv[1], encoding="utf-8") as source:
    result = json.load(source)
sketch = result[0] if isinstance(result, list) else result
curves = {curve["id"]: curve for curve in sketch["curves"]}
cell = [curves[f"l{i}"] for i in range(5, 11)]
vertices = [cell[0]["start_at"]] + [curve["end_at"] for curve in cell]
center = [sum(point[axis] for point in vertices[:-1]) / 6 for axis in (0, 1)]
first = cell[0]
angle = math.degrees(
    math.atan2(
        first["end_at"][1] - first["start_at"][1],
        first["end_at"][0] - first["start_at"][0],
    )
)
assert math.isclose(angle, -11.0, abs_tol=1e-8), angle
assert math.isclose(center[0], 0.0, abs_tol=1e-8), center
assert math.isclose(center[1], -17.320508075688775, abs_tol=1e-8), center
assert sketch["world_plane"]["x_dir"] == [0.0, 1.0, 0.0]
assert math.isclose(sketch["world_plane"]["y_dir"][0], -math.sqrt(3) / 2, abs_tol=1e-12)
print(f"first cell edge={angle:.6f} deg, center=({center[0]:.6f}, {center[1]:.6f}) mm")
