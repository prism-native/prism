# `@prism-desktop/cli`

Zero-dependency npm wrapper for the **Prism** standalone desktop runtime.

## Developer Usage (Once Published)

```bash
npx @prism-desktop/cli init my-app
npx @prism-desktop/cli dev my-app
npx @prism-desktop/cli build my-app
```

## Setup Before Publishing

1. Update `"name"` and `"prism.repository"` (`"your-github-user/prism"`) in `package.json`.
2. Push a matching Git tag (e.g. `git tag v0.2.0 && git push --tags`) so `.github/workflows/release.yml` builds and attaches `prism-win-x64.exe`, `prism-macos-arm64`, `prism-macos-x64`, and `prism-linux-x64` to the GitHub Release.
3. Publish to npm:
   ```bash
   cd packages/cli
   npm publish --access public
   ```

## Local Testing

When run inside the Prism monorepo, `bin/prism.js` automatically detects `target/release/prism(.exe)` or `target/debug/prism(.exe)` without downloading from GitHub:

```bash
node packages/cli/bin/prism.js --help
node packages/cli/bin/prism.js dev examples/demo-app
```
