# Pillar C: The User Experience (Frontend Layer)

## Overview
The frontend layer provides the interface for users to interact with their biometric hardware. It bridges the gap between the browser's WebAuthn API and the Polkadot blockchain.

## Technical Details
*   **Goal**: Frictionless, "No-Seed-Phrase" user onboarding and transaction signing.
*   **Tech Stack**: 
    *   **React**: For the UI components.
    *   **@simplewebauthn/browser**: To interface with the browser's WebAuthn implementation (FaceID, TouchID, Windows Hello).
    *   **ethers.js / polkadot-js**: To interact with the Solidity contracts and the Polkadot network.

## The Flow
1.  **Create Account**:
    *   User clicks "Create Account".
    *   Frontend triggers `navigator.credentials.create()`.
    *   User performs biometric check (FaceID/TouchID).
    *   Public key is extracted and sent to the `PasskeyVault` factory/contract on Polkadot.
2.  **Send Transaction**:
    *   User initiates a transfer.
    *   Frontend triggers `navigator.credentials.get()`.
    *   User performs biometric check.
    *   The generated signature, `authenticatorData`, and `clientDataJSON` are sent to the `PasskeyVault` contract for verification.

## Implementation Strategy
1.  Set up a React project with Vite.
2.  Implement the WebAuthn registration and authentication wrappers.
3.  Build a dashboard to show the "Vault" balance and transaction history.
