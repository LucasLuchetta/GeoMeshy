// Build the engine and put it where Tauri packs it, next to the Studio program.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "../..");
const target = execFileSync("rustc", ["-vV"], { encoding: "utf8" }).match(/host: (\S+)/)[1];
const exe = process.platform === "win32" ? ".exe" : "";
execFileSync("cargo", ["build", "--release", "--locked", "-p", "geomeshy-cli"], { cwd: root, stdio: "inherit" });
const out = path.join(root, "studio/src-tauri/binaries");
fs.mkdirSync(out, { recursive: true });
fs.copyFileSync(path.join(root, `target/release/geomeshy${exe}`), path.join(out, `geomeshy-${target}${exe}`));
