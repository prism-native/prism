# `@prism-native/cli`

Zero-dependency npm wrapper for the **Prism** standalone desktop runtime.

## Developer Usage (Once Published)

```bash
npx @prism-native/cli init my-app
npx @prism-native/cli dev my-app
npx @prism-native/cli build my-app
```

## Setup Before Publishing

1. Update `"name"` and `"prism.repository"` (`"your-github-user/prism"`) in `package.json`.
2. Push a Git tag matching the workspace version in `Cargo.toml` so `.github/workflows/release.yml` builds and attaches `prism-win-x64.exe`, `prism-macos-arm64`, `prism-macos-x64`, and `prism-linux-x64` to the GitHub Release.
3. Publish to npm:
   ```bash
   cd packages/cli
   npm publish --access public
   ```

## Local Testing

When run inside the Prism monorepo, `src/cli.ts` automatically detects `target/release/prism(.exe)` or `target/debug/prism(.exe)` without downloading from GitHub:

```bash
node packages/cli/bin/prism.mjs --help
node packages/cli/bin/prism.mjs dev examples/demo-app
```

## Versioning

The workspace version in the root `Cargo.toml` is the release source of truth. Bump it and
refresh the generated package metadata with:

```bash
cd packages/cli
npm run version:bump -- patch   # or minor / major
```

Then publish normally:

```bash
npm publish --access public
```
