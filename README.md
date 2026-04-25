# MoodFlow Pay
Mood-based micropayment app with rewards on Stellar

## Problem
Students spend money on emotional coping without tracking or benefits.

## Solution
Mood-tagged micropayments are logged on-chain and rewarded using Soroban smart contracts.

## Timeline
2–3 day MVP

## Stellar Features
XLM micropayments, Soroban smart contracts

## Vision and Purpose
Turn emotional habits into structured financial behavior for students

## Prerequisites
- Rust
- Soroban CLI

## Build
soroban contract build

## Test
cargo test

## Deploy
soroban contract deploy

## Example
soroban contract invoke \
--id CONTRACT_ID \
--fn log_mood \
--arg USER \
--arg happy \
--arg 3

## License
MIT

https://stellar.expert/explorer/testnet/tx/c77d11f22c76cc20cedc943222675399ebce34107b1001c21123e36d7db6d5c4