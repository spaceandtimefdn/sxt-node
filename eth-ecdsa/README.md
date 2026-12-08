# `eth-ecdsa`
A 4th signature type to polkadot runtimes: EthEcdsa. It is a normal ECDSA signature, but expects data to be signed as an ethereum signed message. Associates the public key with AccountId32s like `0x000000000000000000000000<eth address>`.

Also adds a post-quantum ML-DSA-44 (FIPS 204) type, MlDsa44, whose AccountId32 is the blake2_256 hash of its public key. About half of these ids are also valid Ed25519/Sr25519 keys, which are not quantum-safe while those variants are enabled, so choose keys whose id is neither. For a hybrid key, use a 2-of-2 multisig of an MlDsa44 account and a classical account.
