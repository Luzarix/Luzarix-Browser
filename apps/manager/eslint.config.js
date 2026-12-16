// Lint rules of the manager (ADR 0000, rule 8): small files and functions, and import boundaries —
// `app` may use everything; a feature uses `shared` and `i18n` only (its own files by relative paths);
// `shared` and `i18n` never reach up into features or the app.
import js from "@eslint/js";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

const size = {
  "max-lines": ["error", { max: 250, skipBlankLines: true, skipComments: true }],
  "max-lines-per-function": ["error", { max: 50, skipBlankLines: true, skipComments: true, IIFEs: true }],
};

const upward = (groups) => ({
  "no-restricted-imports": [
    "error",
    { patterns: [{ group: groups, message: "Imports go down: app → features → shared / i18n." }] },
  ],
});

export default tseslint.config(
  { ignores: ["dist", "src-tauri", "node_modules"] },
  js.configs.recommended,
  ...tseslint.configs.recommended,
  {
    files: ["src/**/*.{ts,tsx}"],
    plugins: { "react-hooks": reactHooks },
    rules: {
      ...reactHooks.configs.recommended.rules,
      ...size,
      "@typescript-eslint/no-unused-vars": ["error", { argsIgnorePattern: "^_" }],
    },
  },
  { files: ["src/features/**/*.{ts,tsx}"], rules: upward(["@/app/*", "@/features/*", "../../*"]) },
  { files: ["src/shared/**/*.{ts,tsx}", "src/i18n/**/*.{ts,tsx}"], rules: upward(["@/app/*", "@/features/*"]) },
  { files: ["src/**/*.test.ts"], rules: { "max-lines-per-function": "off" } },
);
