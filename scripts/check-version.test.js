import { expect, test } from "vitest";
import { versionProblem } from "./check-version.js";

const same = {
  "package.json": "0.6.0",
  "src-tauri/Cargo.toml": "0.6.0",
  "src-tauri/tauri.conf.json": "0.6.0",
};

test("le même numéro partout", () => {
  expect(versionProblem(same)).toBeNull();
  expect(versionProblem(same, "v0.6.0")).toBeNull();
});

test("un fichier oublié", () => {
  const problem = versionProblem({ ...same, "src-tauri/Cargo.toml": "0.5.0" });
  expect(problem).toContain("src-tauri/Cargo.toml : 0.5.0");
});

test("une étiquette qui ne correspond pas", () => {
  expect(versionProblem(same, "v0.7.0")).toContain("v0.7.0");
});
