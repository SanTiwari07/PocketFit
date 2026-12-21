// Collect the shipped Cargo packages for the current target, including their
// own copyright text. Resolve package names through Cargo, never user input.
import { execFileSync } from "node:child_process";
import {
  readFile,
  writeFile,
  readdir,
  copyFile,
  mkdir,
} from "node:fs/promises";
import { dirname, join, resolve } from "node:path";

const stage = process.argv[2];
if (!stage) throw Error("Supply an output directory");
const out = resolve(stage);
const run = (exe, args) =>
  execFileSync(exe, args, {
    encoding: "utf8",
    windowsHide: true,
    maxBuffer: 32 * 1024 * 1024,
  });
const entries = run("cargo", [
  "tree",
  "--locked",
  "--offline",
  "--prefix",
  "none",
  "--format",
  "{p}",
  "-e",
  "normal",
  "-p",
  "pocketfit-server",
]);
const packages = new Set(
  entries
    .trim()
    .split(/\r?\n/)
    .map((line) => line.split(" ").slice(0, 2).join(" ")),
);
const target = run("rustc", ["--version", "--verbose"]).match(
  /^host: (\S+)/m,
)?.[1];
if (!target) throw Error("Cannot identify the native Rust toolchain");
const { packages: metadata } = JSON.parse(
  run("cargo", [
    "metadata",
    "--locked",
    "--format-version",
    "1",
    "--filter-platform",
    target,
  ]),
);
const notices = [
  "PocketFit server licenses for this build. Team code is covered by the adjacent LICENSE.",
];
const seen = new Set();
const read = async (path) =>
  (await readFile(path, "utf8")).trim().replaceAll("\r\n", "\n");
for (const p of metadata) {
  const name = p.name + " v" + p.version;
  if (!packages.has(name)) continue;
  seen.add(name);
  if (!p.source && ["pocketfit-server", "pocketfit-vision"].includes(p.name))
    continue;
  const base = dirname(p.manifest_path);
  const files = (await readdir(base, { withFileTypes: true }))
    .filter(
      (e) =>
        e.isFile() && /^(licen[cs]e|copying|notice|copyright)/i.test(e.name),
    )
    .map((e) => e.name)
    .sort();
  if (p.name === "aws-lc-sys") files.push("aws-lc/LICENSE");
  if (!files.length) throw Error("Review license files for " + name);
  notices.push(
    name +
      "  |  " +
      p.license +
      "\nhttps://crates.io/crates/" +
      p.name +
      "/" +
      p.version,
  );
  for (const f of files) notices.push(f + "\n\n" + (await read(join(base, f))));
}
if (seen.size !== packages.size) throw Error("Incomplete library list");
await writeFile(
  join(out, "server-notices.txt"),
  notices.join("\n\n" + "-".repeat(72) + "\n\n") + "\n",
);
const docs = join(
  run("rustc", ["--print", "sysroot"]).trim(),
  "share/doc/rust",
);
const lib = join(out, "rust-library");
await mkdir(join(lib, "licenses"), { recursive: true });
await copyFile(
  join(docs, "COPYRIGHT-library.html"),
  join(lib, "COPYRIGHT-library.html"),
);
for (const entry of await readdir(join(docs, "licenses"), {
  withFileTypes: true,
})) {
  if (entry.isFile() && entry.name.endsWith(".txt"))
    await copyFile(
      join(docs, "licenses", entry.name),
      join(lib, "licenses", entry.name),
    );
}
console.log(
  seen.size +
    " Cargo packages accounted for, including both workspace packages",
);
