// Vérifie que les trois fichiers qui portent le numéro de version sont
// d'accord, et avec l'étiquette (tag) de la publication si on la donne :
//
//   node scripts/check-version.js v0.6.0
//
// Lancé par `npm run check`, et par GitHub avant de publier une version.

import { readFileSync } from "node:fs";
import process from "node:process";
import { fileURLToPath, URL } from "node:url";

/**
 * Ce qui ne va pas, ou `null` si tout concorde. `versions` : le numéro lu
 * dans chaque fichier.
 */
export function versionProblem(versions, tag) {
  const numbers = new Set(Object.values(versions));
  if (numbers.size > 1) {
    const list = Object.entries(versions).map(([file, version]) => `  ${file} : ${version}`);
    return `Numéros de version différents :\n${list.join("\n")}`;
  }
  const [version] = numbers;
  if (tag && tag !== `v${version}`) return `Étiquette ${tag}, mais version ${version}.`;
  return null;
}

/** Lit les numéros de version du projet. */
function readVersions() {
  const read = (file) => readFileSync(new URL(`../${file}`, import.meta.url), "utf8");
  const json = (file) => JSON.parse(read(file)).version;
  return {
    "package.json": json("package.json"),
    // La première ligne « version = "..." » est celle de l'application.
    "src-tauri/Cargo.toml": /^version = "(.+)"/m.exec(read("src-tauri/Cargo.toml"))?.[1],
    "src-tauri/tauri.conf.json": json("src-tauri/tauri.conf.json"),
  };
}

// Seulement quand on lance ce fichier, pas quand un test l'importe.
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const problem = versionProblem(readVersions(), process.argv[2]);
  if (problem) {
    process.stderr.write(`${problem}\n`);
    process.exitCode = 1;
  }
}
