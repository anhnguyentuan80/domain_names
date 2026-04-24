# Project Title

Domain Names – A Soroban Smart Contract for Blockchain Domain Registration on Stellar

## Project Vision

This project demonstrates **decentralized domain name registration** on the Stellar blockchain using Soroban smart contracts. It provides:
- How to write a Soroban smart contract in Rust
- How to manage persistent storage (domain mappings)
- How to handle admin and owner-based authorization
- How to deploy and interact with contracts on Stellar Testnet

The goal is to enable a decentralized domain name system where users can register, transfer, and resolve domain names on Stellar.

---

## Description

A Soroban smart contract that enables **blockchain-based domain name registration** on Stellar Testnet. The contract allows:
- An admin to register new domain names
- Domain owners to transfer ownership
- Anyone to resolve a domain hash to its owner
- Public lookup of domain information

---

## Features

### 1. Admin Domain Registration
- Only the admin can register new domains
- Each domain is identified by a unique hash
- Domain stores name and owner information on-chain

### 2. Owner Transfer
- Domain owners can transfer ownership to another address
- Owner authorization required for transfers
- Full on-chain transfer history through contract state

### 3. Public Resolution
- Anyone can resolve a domain hash to find the owner
- Public access to domain information (name, owner, registration status)
- No authentication required for reads

### 4. Beginner-Friendly
- Clear, readable Rust code for Soroban
- Minimal, working example for learning
- Follows Soroban SDK best practices

### 5. On-chain Transparency
- All domain registrations stored permanently on blockchain
- Anyone can verify domain ownership

---

## Contract Functions

| Function | Auth | Description |
|----------|------|-------------|
| `init(admin)` | - | Initialize contract with admin address |
| `register_domain(admin, domain_hash, owner, name)` | Admin | Register a new domain |
| `transfer_domain(domain_hash, new_owner)` | Owner | Transfer domain to new owner |
| `resolve_domain(domain_hash)` | - | Get owner of a domain |
| `get_domain_info(domain_hash)` | - | Get full domain info (name, owner, registered) |

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CCLSIJSJKSMYJMLLX2QSRYJNSFS24ASXXCY32OD4F3UTJYKNLNJJGVZC](https://stellar.expert/explorer/testnet/tx/063229344a4e4ab3a2da3a1e15648a82a03a0ab4e5cc34299936a48f7f2971a4)

![screenshot](https://i.ibb.co/DfSPmWr1/image.png)

---

## Future Scopes

### 1. Domain Marketplace
- Add buy/sell functionality for domains
- Implement domain pricing mechanisms

### 2. Subdomain Support
- Enable creation of subdomains under registered domains
- Hierarchical domain ownership structure

### 3. Renewal System
- Add domain expiration and renewal logic
- Admin can set renewal periods and fees

### 4. Frontend dApp
- Build a simple web interface using React or plain HTML/JS for easier user interaction
- Domain search and registration UI

### 5. Domain Auctions
- Implement time-based auctions for premium domains
- Multiple parties can bid on domains

### 6. DNSStyle Resolution
- Human-readable domain names stored on-chain
- Integration with Stellar's naming conventions

---

## Profile

- **Name:** <!-- Fill github name -->
