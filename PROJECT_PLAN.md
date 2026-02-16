# PolkaPass: Native WebAuthn Engine for Polkadot

## 1. The Vision
To eliminate Seed Phrases on Polkadot. By bridging Rust’s cryptographic performance with Solidity’s logic, PolkaPass allows users to sign transactions using FaceID, TouchID, or Windows Hello for a fraction of the cost of standard Ethereum.

## 2. Technical Architecture

### Pillar A: The Rust "Turbocharger" (PVM Layer)
* **Goal**: High-performance cryptographic verification.
* **Tech**: Rust compiled for PVM (RISC-V).
* **Crates**: `p256`, `webauthn-rs-proto`.
* **Task**: Perform `secp256r1` (P-256) verification, which is natively used by Apple and Google but expensive in Solidity.
* **Interface**: Exposed as a Precompile in `pallet-revive`.

### Pillar B: The Solidity "Command Center" (EVM Layer)
* **Goal**: Logic and Asset Management.
* **Interface**: `IPolkaPass.sol` defining parameters: `PubKeyX`, `PubKeyY`, `AuthenticatorData`, `ClientDataJSON`, and `Signature`.
* **Smart Wallet**: A "Passkey-Secured Vault" contract that stores the user's Passkey Public Key and releases funds only via biometric signature verification through the Rust Precompile.

### Pillar C: The User Experience (Frontend Layer)
* **Goal**: Frictionless Onboarding.
* **Tech**: React + `@simplewebauthn/browser`.
* **Flow**:
    1. **Create Account**: Browser biometric popup -> Public key sent to Polkadot.
    2. **Send Transaction**: FaceID/TouchID popup -> Signature sent to Solidity contract.

## 3. Deliverables
1. **The Precompile Code**: Rust implementation for native PVM execution.
2. **The Smart Contract**: A Passkey-secured vault.
3. **The Performance Report**: Gas comparison (Solidity vs. PolkaPass).
4. **The Frontend**: A polished React dashboard for Passkey management and transactions.

## 4. Implementation Roadmap

### Phase 1: Rust PVM Implementation
- [ ] Initialize Rust project for PVM.
- [ ] Implement `secp256r1` verification using the `p256` crate.
- [ ] Define the precompile interface for `pallet-revive`.

### Phase 2: Solidity Layer
- [ ] Write `IPolkaPass.sol` interface.
- [ ] Write `PasskeyVault.sol` smart wallet.
- [ ] Implement logic to call the Rust precompile.

### Phase 3: Frontend Layer
- [ ] Initialize React + Vite project.
- [ ] Integrate `@simplewebauthn/browser` for WebAuthn registration and signing.
- [ ] Build UI for "Create Account" and "Send Transaction".

### Phase 4: Integration & Testing
- [ ] Deploy PVM precompile to a local Polkadot node (`pallet-revive`).
- [ ] Deploy Solidity contracts.
- [ ] End-to-end testing of biometric transaction signing.
- [ ] Benchmarking gas usage.
