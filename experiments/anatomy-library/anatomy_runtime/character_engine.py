"""Mixed procedural/imported morph runtime and compact agent recipes."""
import argparse
import hashlib
import json
from pathlib import Path

import numpy as np

from .morph_engine import MorphEngine
from .morph_glb import export_glb
from .target_assets import TargetAsset


class CharacterEngine(MorphEngine):
    def __init__(self, manifest=None):
        super().__init__()
        self.assets = {}
        self.correctives = []
        self.manifest_sha256 = None
        self.asset_sha256 = {}
        if manifest is not None:
            path = Path(manifest).resolve()
            raw = path.read_bytes()
            self.manifest_sha256 = hashlib.sha256(raw).hexdigest()
            data = json.loads(raw)
            if data.get("schema") != 1 or data.get("reference_sha256") != self.reference_digest:
                raise ValueError("manifest/reference mismatch")
            for item in data.get("controls", []):
                name = item["id"]
                if name in self.specs:
                    raise ValueError("duplicate control: "+name)
                self.assets[name] = self._load_parts(path.parent, item)
                spec = {"id": name, "kind": "imported", "category": item["category"]}
                self.specs[name] = spec
                self.catalog["controls"].append(spec)
            for item in data.get("correctives", []):
                conditions = item["conditions"]
                if len(conditions) < 2 or any(k not in self.specs or type(v) is not int or v not in (-1, 1) for k,v in conditions.items()):
                    raise ValueError("invalid corrective conditions")
                start = item.get("start", 0.5)
                if type(start) not in (int, float) or not 0 <= start < 1:
                    raise ValueError("invalid corrective threshold")
                if item["id"] in self.specs or any(c[0] == item["id"] for c in self.correctives):
                    raise ValueError("duplicate corrective")
                self.correctives.append((item["id"], conditions, start, self._load_parts(path.parent, item)))
            for name, weights in data.get("presets", {}).items():
                if name in self.catalog["presets"]:
                    raise ValueError("duplicate preset")
                self.catalog["presets"][name] = weights
                self.weights(name)

    def _load_parts(self, directory, item):
        entries = item["parts"]
        if set(entries) != set(self.parts):
            raise ValueError("each anatomy part must be explicitly mapped or null")
        assets = {}
        for part, filename in entries.items():
            if filename is None:
                continue
            file = (directory / filename).resolve()
            if not file.is_relative_to(directory):
                raise ValueError("target path outside manifest directory")
            v, f, _ = self.parts[part]
            asset = TargetAsset.load(file, v, f)
            if asset.name != item["id"] or asset.category != item["category"]:
                raise ValueError("target identity/category mismatch")
            # A split UV seam must not crack due to imported displacements.
            _, first, inverse = np.unique(v, axis=0, return_index=True, return_inverse=True)
            inverse = inverse.reshape(-1)
            for d in (asset.positive, asset.negative):
                if not np.allclose(d, d[first[inverse]], atol=1e-9, rtol=0):
                    raise ValueError("target opens coincident seams")
            assets[part] = asset
            self.asset_sha256[str(file.relative_to(directory))] = hashlib.sha256(file.read_bytes()).hexdigest()
        if not assets or not any(np.any(a.positive) or np.any(a.negative) for a in assets.values()):
            raise ValueError("empty imported target")
        return assets

    def target(self, name, part):
        return self.signed_target(name, part, 1)

    def signed_target(self, name, part, sign):
        if sign not in (-1, 1) or name not in self.specs or part not in self.parts:
            raise ValueError("invalid target")
        if name not in self.assets:
            return super().target(name, part)*sign
        asset = self.assets[name].get(part)
        if asset is None:
            return np.zeros_like(self.parts[part][0])
        return asset.positive if sign == 1 else asset.negative

    def correction_weights(self, weights):
        w = self.weights(overrides=weights)
        return {name: float(np.prod([np.clip((w[k]*direction-start)/(1-start), 0, 1) for k,direction in conditions.items()]))
                for name,conditions,start,_ in self.correctives}

    def vertices(self, weights, part):
        w = self.weights(overrides=weights)
        v = self.parts[part][0].copy()
        for k, a in w.items():
            if a:
                v += abs(a)*self.signed_target(k, part, 1 if a > 0 else -1)
        strengths = self.correction_weights(w)
        for name,_,_,assets in self.correctives:
            if part in assets:
                v += strengths[name]*assets[part].positive
        return v

    def audit(self, weights, triangle_budget=20000):
        report = super().audit(weights, triangle_budget)
        report.update({"engine_version": 2, "manifest_sha256": self.manifest_sha256,
                       "asset_sha256": dict(self.asset_sha256), "corrective_weights": self.correction_weights(weights),
                       "imported_controls": sorted(self.assets)})
        return report

    def discover(self):
        return {"reference_sha256": self.reference_digest, "parts": list(self.parts),
                "manifest_sha256": self.manifest_sha256, "asset_sha256": dict(self.asset_sha256),
                "controls": [{"id": k, "kind": s["kind"], "category": s.get("category", "other")} for k,s in self.specs.items()],
                "presets": list(self.catalog["presets"]), "correctives": [c[0] for c in self.correctives]}

    def recipe_weights(self, recipe):
        if recipe.get("schema") != 1 or recipe.get("reference_sha256") != self.reference_digest:
            raise ValueError("recipe/reference mismatch")
        if recipe.get("manifest_sha256") != self.manifest_sha256:
            raise ValueError("recipe/manifest mismatch")
        if recipe.get("asset_sha256", {}) != self.asset_sha256:
            raise ValueError("recipe/asset mismatch")
        return self.weights(recipe.get("preset", "neutral"), recipe.get("weights", {}))

    def export(self, recipe, *, native=False, targets=None):
        if native and self.correctives:
            raise ValueError("correctives are nonlinear: use baked export")
        return export_glb(self, self.recipe_weights(recipe), native=native, targets=targets)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--manifest", type=Path)
    p.add_argument("--discover", action="store_true")
    p.add_argument("--recipe", type=Path)
    p.add_argument("--out", type=Path)
    p.add_argument("--native", action="store_true")
    p.add_argument("--targets", help="comma-separated native targets")
    args = p.parse_args()
    e = CharacterEngine(args.manifest)
    if args.discover:
        print(json.dumps(e.discover(), indent=2))
        return
    if not args.recipe or not args.out or args.out.suffix.lower() != ".glb":
        p.error("provide --recipe and --out path.glb")
    recipe = json.loads(args.recipe.read_text())
    weights = e.recipe_weights(recipe)
    blob, metadata = e.export(recipe, native=args.native, targets=args.targets.split(",") if args.targets else None)
    report = e.audit(weights)
    report["export"] = metadata
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(blob)
    args.out.with_suffix(".audit.json").write_text(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
