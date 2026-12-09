# `multi-signature`
A 4th signature type to polkadot runtimes: EthEcdsa. It is a normal ECDSA signature, but expects data to be signed as an ethereum signed message. Associates the public key with AccountId32s like `0x000000000000000000000000<eth address>`.

Also adds a post-quantum SLH-DSA-SHA2-128s (FIPS 205) type, SlhDsa128s, whose AccountId32 is its public key. About half of these ids are also valid Ed25519/Sr25519 keys, which are not quantum-safe while those variants are enabled, so choose keys whose id is neither.
