# Minimal EVM Wallet

A small, auditable, native desktop wallet for EVM networks. The repository currently implements specification Phases 0 through 2: a read-only `eframe` wallet shell, chain configuration, exact integer amount conversion, explorer URL construction, RPC chain verification, and native balance queries. It does not import keys or sign transactions.

## Build and run

Rust 1.95 or newer is required by the specified GUI dependency versions.

```bash
cargo build --release
cargo run --release
```

Prebuilt packages for Linux (ARM64 and x86_64), macOS (ARM64 and x86_64), and Windows (x86_64) are attached to tagged GitHub releases. The packages are not signed by platform-trusted release certificates, so your operating system may require explicit approval before first launch.

### Opening the macOS build

The current macOS bundles have an ad-hoc integrity signature, but they are not signed with an Apple Developer ID or notarized. Gatekeeper can therefore quarantine a bundle downloaded from GitHub and report that it is damaged. After verifying that the archive came from this repository and that its SHA-256 digest matches `SHA256SUMS.txt`, move the app to `/Applications` and run:

```bash
xattr -dr com.apple.quarantine "/Applications/EVM Wallet.app"
open "/Applications/EVM Wallet.app"
```

Do not remove quarantine from an app obtained from an untrusted source. A future Developer ID-signed and notarized release will not require this workaround.

## Continuous integration and releases

Pull requests and pushes to `main` run formatting, Clippy, and tests. Pushing a version tag triggers all platform builds and creates a GitHub release:

```bash
git tag v0.1.0
git push origin v0.1.0
```

Release jobs test each optimized binary after compilation. Linux uses a virtual X11 display, and macOS starts the signed application executable; both must remain alive for 10 seconds. GitHub's hosted Windows runner has no reliable interactive desktop/OpenGL session, so the final Windows executable runs its headless `--smoke-test` path to initialize egui styling and validate built-in configuration. This does not reproduce browser-download quarantine or every end-user desktop configuration.

Linux packages require an X11 desktop and the corresponding runtime libraries. The macOS application bundles are not notarized, and Windows executables are not Authenticode-signed.

Use Anvil or a testnet first once network features are implemented.

## Security boundaries

- V1 targets EVM networks only.
- Switching networks is not bridging; assets on separate chains are separate.
- Later phases will store private keys in a standard locally encrypted keystore and sign locally.
- RPC and explorer services are external parties. They can observe queried addresses, IP addresses, and related network metadata.
- This software has not undergone a professional security audit and should not hold large-value assets.
- Before confirming any future transaction, verify its Chain ID, recipient, and amount.
- The application aims to minimize plaintext secret lifetime and zeroize owned secret buffers where practical; this is risk reduction, not a guarantee against memory attacks.

## Configuration

The built-in Ethereum (chain 1) and BNB Smart Chain (chain 56) metadata deliberately contains empty RPC URLs. In the application, select a network, enter its HTTP(S) RPC URL, and choose **SAVE & TEST**. Then enter a public `0x` address and choose **APPLY** to query its native balance. RPC URLs are stored in the user-specific application data directory; never commit API keys.

Phase 2 is strictly read-only. The public address field is a development-only account selector: no private key, keystore, signer, transfer, or unlock capability exists yet. Every connection calls `eth_chainId`; a mismatch is displayed and balance use is blocked for that endpoint.

## Implementation notes

- The implementation follows the specification baseline of `eframe`/`egui` 0.36.1 and Alloy 2.4.1.
- `eframe` 0.36.1 uses `App::ui(&mut egui::Ui, ...)`; the desktop shell follows that current API instead of the older `App::update(&egui::Context, ...)` callback shape.
- On Linux, the GUI build requires the normal X11/Wayland development libraries used by `eframe`.

## Known limitations

Everything from Phase 3 onward remains intentionally unavailable, including keystores, private-key import, signing, transfers, token support, and transaction history. RPC endpoints may include secrets in their URL and are stored locally; UI masking is planned for the settings phase. Detailed RPC errors are intentionally reduced to safe categories.
