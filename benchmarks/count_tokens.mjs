import { readFile } from "node:fs/promises";
import { dirname, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { Tiktoken } from "js-tiktoken/lite";
import cl100kRanks from "js-tiktoken/ranks/cl100k_base";
import o200kRanks from "js-tiktoken/ranks/o200k_base";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const defaults = [
  "examples/robot_arm/robot.geo",
  "examples/robot_arm/robot.rhai",
  "examples/robot_arm/robot_detail.geo",
  "examples/robot_arm/robot_detail.rhai",
  "benchmarks/forma/robot_detail.forma",
];
const paths = process.argv.slice(2).length ? process.argv.slice(2) : defaults;
const encoders = [
  ["cl100k_base", new Tiktoken(cl100kRanks)],
  ["o200k_base", new Tiktoken(o200kRanks)],
];

console.log("file\tbytes\tencoding\ttokens");
for (const input of paths) {
  const absolute = resolve(input);
  const source = await readFile(absolute, "utf8");
  const bytes = Buffer.byteLength(source, "utf8");
  for (const [encoding, tokenizer] of encoders) {
    console.log(`${relative(root, absolute)}\t${bytes}\t${encoding}\t${tokenizer.encode(source).length}`);
  }
}

for (const [, tokenizer] of encoders) tokenizer.free?.();
