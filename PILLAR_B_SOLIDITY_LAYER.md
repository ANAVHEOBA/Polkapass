# Pillar B: The Solidity "Command Center" (EVM Layer)

## Overview
The Solidity layer acts as the user-facing interface and the "brain" of the smart wallet. It stores the user's public keys and coordinates the verification process by calling the Rust PVM precompile.

## Technical Details
*   **Goal**: Logic, state management, and asset security.
*   **Interface**: `IPolkaPass.sol`
    *   Parameters: `PubKeyX`, `PubKeyY`, `AuthenticatorData`, `ClientDataJSON`, and `Signature`.
*   **Smart Wallet**: `PasskeyVault.sol`
    *   Stores the user's registered Passkey Public Key.
    *   Verifies incoming transaction signatures by calling the Rust Precompile.
*   **Gas-Saver Logic**: Uses the PVM precompile to reduce verification costs by ~95% compared to on-chain Solidity verification.

## Implementation Strategy
1.  Define the `IPolkaPass` interface to match the Rust precompile's input requirements.
2.  Develop the `PasskeyVault` contract with ownership logic tied to the biometric public key.
3.  Implement the `verify` function that performs the static call to the precompile address.
