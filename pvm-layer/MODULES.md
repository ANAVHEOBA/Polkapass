# Pillar A: PVM Modular Monolith Architecture

This layer serves as the high-performance cryptographic engine. It is designed as a **Modular Monolith** to ensure clean separation of concerns while maintaining the performance benefits of a single PVM execution unit.

## 1. Module: `crypto_engine` (The Core)
*   **Responsibility**: Low-level elliptic curve operations.
*   **Logic**: 
    *   Wraps the `p256` crate.
    *   Handles `secp256r1` signature verification (ECDSA).
    *   Optimized for RISC-V targets to ensure minimal gas consumption.

## 2. Module: `webauthn_parser` (The Translator)
*   **Responsibility**: Decoding and validating WebAuthn-specific structures.
*   **Logic**: 
    *   Parses `AuthenticatorData` (flags, counter, etc.).
    *   Handles `ClientDataJSON` verification (checking challenge and origin).
    *   Converts raw browser bytes into a format the `crypto_engine` can process.

## 3. Module: `precompile_interface` (The Bridge)
*   **Responsibility**: Handling the Solidity-to-Rust communication.
*   **Logic**: 
    *   Implements the `pallet-revive` precompile entry point.
    *   Decodes input bytes from the EVM (ABI-encoded parameters).
    *   Encodes the result (boolean/error codes) back into EVM-compatible format.

## 4. Module: `security_guard` (The Validator)
*   **Responsibility**: Preventing common WebAuthn-related attacks.
*   **Logic**: 
    *   Replay attack prevention (verifying the `challenge`).
    *   Ensuring the `User Presence` (UP) and `User Verification` (UV) flags are correctly set in the `authData`.

## 5. Module: `registry` (The Dispatcher)
*   **Responsibility**: Managing the internal flow.
*   **Logic**: 
    *   Coordinates the execution between the parser, the engine, and the interface.
    *   Acts as the central "Router" for the modular monolith.
