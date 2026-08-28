# Security policy

## Threat model

The wallet is intended to reduce accidental key exposure and wrong-chain/wrong-intent signing. It does not defend a user against a compromised operating system, malicious dependencies, physical access to an unlocked machine, or all memory-forensics attacks.

## Secret handling and keystore format

Phases 0 and 1 contain no private-key handling. A later phase will use a standard encrypted keystore implementation supplied by Alloy rather than custom cryptography. Plaintext secret lifetimes will be minimized, owned buffers will be zeroized where practical, and UI state will never own a signer. No plaintext-key export is planned for V1.

## RPC trust assumptions

RPC endpoints are untrusted input. They may report false balances, chain data, fee estimates, or failures. Before any future write, the application must verify the RPC chain ID. Recipient and amount come from local user intent and must not be changed by an RPC response.

## Explorer and indexer privacy

External RPC, explorer, and indexer operators may learn queried public addresses, IP addresses, timing, and other network metadata. History failure must not disable the rest of the wallet.

## Logging policy

Private keys, passwords, decrypted keystore content, signers, and RPC/explorer API keys must never be logged. Public addresses, transaction hashes, amounts, and redacted endpoint URLs may be logged when diagnostically necessary.

## Dependency policy

Cryptography, signing, transaction encoding, and keystore primitives must come from maintained ecosystem libraries. Dependencies should be reviewed and audited before releases. Custom cryptography is prohibited.

## Reporting security issues

Do not open a public issue containing exploit details or secrets. Contact the repository owner privately with reproduction steps, affected versions, and impact. Never include a real private key or wallet password in a report.

