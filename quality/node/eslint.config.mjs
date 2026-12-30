import { readFileSync, readdirSync, realpathSync } from "node:fs";
import { createRequire } from "node:module";

// WHY: a copy of this repo holds no node_modules, so the rules are found beside the eslint running
const js = createRequire(realpathSync(process.argv[1]))("@eslint/js");

const BARS = {
    "max-lines-per-function": ["error", { max: 10, skipBlankLines: true, skipComments: true }],
    "max-params": ["error", 3],
    "max-depth": ["error", 2],
    complexity: ["error", 5],
    "max-lines": ["error", 200],
    eqeqeq: "error",
    "no-eval": "error",
    "no-implied-eval": "error",
    "no-new-func": "error",
    "no-shadow": "error",
    "no-var": "error",
    "prefer-const": "error",
    "no-redeclare": ["error", { builtinGlobals: false }],
    "no-unused-vars": ["error", { vars: "local" }],
};

const BROWSER = [
    "AbortSignal",
    "Blob",
    "TextDecoder",
    "browser",
    "document",
    "fetch",
    "setInterval",
    "setTimeout",
    "clearTimeout",
    "wasm_bindgen",
    "window",
];
const NODE = ["AbortSignal", "Blob", "Response", "TextDecoder", "URL", "process", "structuredClone"];
const DECLARED = /^(?:async )?(?:function|const|let) (\w+)/gm;

// WHY: the extension's scripts share one scope, so what one declares the others may use
const shared = readdirSync("extension")
    .filter((name) => name.endsWith(".js"))
    .flatMap((name) => [...readFileSync(`extension/${name}`, "utf8").matchAll(DECLARED)])
    .map((found) => found[1]);

const known = (names, how) => Object.fromEntries(names.map((name) => [name, how]));

const scripts = (files, sourceType, globals) => ({
    files,
    languageOptions: { sourceType, globals },
});

export default [
    js.configs.recommended,
    { rules: BARS, linterOptions: { noInlineConfig: true } },
    // WHY: the browser check's scenarios run beside the extension's scripts, in the same scope
    scripts(["extension/**/*.js", "features/browser/**/*.js"], "script", {
        ...known(BROWSER, "readonly"),
        ...known(shared, "writable"),
    }),
    scripts(["scripts/**/*.mjs", "quality/**/*.mjs"], "module", known(NODE, "readonly")),
];
