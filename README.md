# btc-cli

A command-line client for **Bitcoin Core's JSON-RPC interface**, written in Rust.
Built for the *Rust for Bitcoin 2.0* take-home assessment: it connects to a local
regtest node managed by [Polar](https://lightningpolar.com), exposes typed commands
for common queries, and can call **any** Bitcoin Core RPC method generically.

```console
$ cargo run -- blockchain-info

  Blockchain
  ────────────────────────────────────────────
  Chain                    regtest
  Blocks                   101
  Headers                  101
  Difficulty               4.656542e-10
  Verification progress    100.00%
```

## Features

- **Typed commands** — `blockchain-info`, `wallet-info`, `balance`, `new-address`
  deserialize node responses into Rust structs (serde), not loose JSON.
- **Generic passthrough** — `rpc <method> [args...]` calls any RPC method;
  arguments are auto-detected as numbers / booleans / JSON, like `bitcoin-cli`.
- **No hardcoded credentials** — configuration via CLI flags, environment
  variables, or a `.env` file.
- **Graceful errors** — bad credentials, unreachable node, unknown methods,
  bad parameters and missing wallets all produce clear messages with fix
  hints and a non-zero exit code. The app never panics on user input.
- **Async** — built on Tokio + reqwest.
- **Pretty output** — colored, aligned panels for info commands; bare pipeable
  values for `balance` and `new-address`. Colors switch off automatically when
  output is redirected.

## Project structure

```
src/
├── main.rs          # entry point: load .env, parse CLI, dispatch, print errors
├── cli.rs           # clap definition of all subcommands
├── config.rs        # RPC connection settings (flags / env / .env)
├── error.rs         # AppError + RpcError with user-facing hints
├── rpc.rs           # minimal async JSON-RPC client (auth, transport, errors)
├── output.rs        # consistent terminal formatting helpers
└── commands/
    ├── blockchain.rs  # blockchain-info (getblockchaininfo, typed)
    ├── wallet.rs      # wallet-info + balance (getwalletinfo/getbalance, typed)
    ├── address.rs     # new-address (getnewaddress)
    └── rpc.rs         # generic passthrough for any RPC method
```

## Part 1 — Setting up Bitcoin Core with Polar

### 1. Install prerequisites

- **Docker Desktop** — <https://www.docker.com/products/docker-desktop/>
  (Polar runs its nodes in Docker containers; start Docker before Polar).
- **Polar** — download the installer for your OS from
  <https://lightningpolar.com> and install it.
- **Rust** — <https://rustup.rs> (any recent stable toolchain).

### 2. Create and start a network

1. Open Polar and click **Create Network**.
2. Give it a name, set the number of **Bitcoin Core** nodes to at least 1
   (Lightning nodes are not needed for this project), and click **Create**.
3. Click **Start** to launch the network. The Bitcoin Core node runs in
   **regtest** mode.

### 3. Get the RPC credentials

Click the Bitcoin Core node in the canvas and open its **Connect** tab.
You'll see:

| Field        | Typical value            |
|--------------|--------------------------|
| RPC Host     | `http://127.0.0.1:18443` |
| RPC Username | `polaruser`              |
| RPC Password | `polarpass`              |

### 4. Configure the application

Copy the example env file and paste in the values from the Connect tab:

```bash
cp .env.example .env
```

```dotenv
BITCOIN_RPC_URL=http://127.0.0.1:18443
BITCOIN_RPC_USER=polaruser
BITCOIN_RPC_PASSWORD=polarpass
# Optional — only needed when more than one wallet is loaded:
# BITCOIN_RPC_WALLET=alice
```

Everything can also be passed as flags (`--rpc-url`, `--rpc-user`,
`--rpc-password`, `--wallet`) or plain environment variables; flags take
precedence over the environment. Run `cargo run -- --help` to see all options.

### 5. Give the wallet some coins (optional but nice)

In Polar, open the node's **Actions** tab and mine a few blocks — mining 101+
blocks makes the first coinbase reward spendable, so balances are non-zero.
If the node reports no wallet, create one first:

```bash
cargo run -- rpc createwallet alice
```

## Building and running

```bash
cargo build          # compile
cargo test           # run the unit tests
cargo run -- <cmd>   # run a command
```

## Part 2 — Commands

All outputs below are real, captured against a regtest node with wallet
`alice` and 101 mined blocks.

### `blockchain-info`

```console
$ cargo run -- blockchain-info

  Blockchain
  ────────────────────────────────────────────
  Chain                    regtest
  Blocks                   101
  Headers                  101
  Difficulty               4.656542e-10
  Verification progress    100.00%
```

### `wallet-info`

```console
$ cargo run -- wallet-info

  Wallet
  ────────────────────────────────────────────
  Name                     alice
  Balance                  50.00000000 BTC
  Unconfirmed              0.00000000 BTC
  Transactions             101
```

### `balance`

```console
$ cargo run -- balance
50.00000000 BTC
```

### `new-address`

```console
$ cargo run -- new-address
bcrt1q6nk8d2apddmfy5dxt4j6k6ggzs4texxetklh6w

$ cargo run -- new-address --type legacy --label donations
miD19mS2uYWpAz7SmsfFXRQwUDwAbk1YNY
```

## Part 3 — Generic RPC

`rpc` forwards any method to the node. Arguments are parsed as JSON where
possible (`200` → number, `true` → boolean, `[1,2]` → array) and fall back to
strings (hashes, addresses), mirroring `bitcoin-cli`.

```console
$ cargo run -- rpc getblockcount
101

$ cargo run -- rpc getblockhash 42
016ac79e93bdbe40cbd7872c8f31311531770ce8194dd7b05df847e8edf9bb30

$ cargo run -- rpc getblock 016ac79e93bdbe40cbd7872c8f31311531770ce8194dd7b05df847e8edf9bb30
{
  "bits": "207fffff",
  "chainwork": "0000000000000000000000000000000000000000000000000000000000000056",
  "confirmations": 60,
  "difficulty": 4.6565423739069247e-10,
  "hash": "016ac79e93bdbe40cbd7872c8f31311531770ce8194dd7b05df847e8edf9bb30",
  "height": 42,
  ...
}
```

## Error handling

Every failure mode required by the assessment produces a clear message and
exit code 1 — no panics, no raw stack traces. Real captured examples:

**Invalid credentials**

```console
$ cargo run -- --rpc-password wrong balance
error: authentication failed: the node rejected the RPC username or password
  hint: copy the credentials from the node's Connect tab in Polar.
```

**Node unreachable**

```console
$ cargo run -- --rpc-url http://127.0.0.1:9999 balance
error: could not connect to Bitcoin Core at http://127.0.0.1:9999 (Connection refused (os error 61))
  hint: is the node running? Check that the RPC URL and port match the node's Connect tab in Polar.
```

**Invalid RPC method**

```console
$ cargo run -- rpc getblockchaininfoo
error: RPC error -32601: Method not found
  hint: this RPC method does not exist — check the spelling (try `rpc help`)
```

**Invalid parameters**

```console
$ cargo run -- rpc getblockhash notanumber
error: RPC error -3: Wrong type passed:
{
    "Position 1 (height)": "JSON value of type string is not of expected type number"
}
  hint: check the number, order and types of the arguments (try `rpc help <method>`)
```

**Missing wallet**

```console
$ cargo run -- --wallet nope balance
error: RPC error -18: Requested wallet does not exist or is not loaded
  hint: no wallet with that name is loaded — create one or pass --wallet <name>
```

## Design decisions & assumptions

- **Hand-rolled JSON-RPC client instead of the `bitcoincore-rpc` crate.**
  The point of the assessment is to demonstrate an understanding of Bitcoin
  Core's JSON-RPC, so the transport layer (~100 lines in `rpc.rs`) is written
  directly with reqwest.
- **Typed where the shape is known, `serde_json::Value` where it isn't.**
  The Part 2 commands deserialize into structs so field access is checked at
  compile time; the generic `rpc` command necessarily returns dynamic JSON.
- **Wallet calls target `/wallet/<name>`** when `--wallet` /
  `BITCOIN_RPC_WALLET` is set, so nodes with several loaded wallets work.
  Without it, the base URL is used, which Bitcoin Core accepts when exactly
  one wallet is loaded.
- **The generic `rpc` command routes through the wallet endpoint** because
  node-level methods are accepted there too, while wallet methods require it.
- **Single-value commands print bare values** (no panel) so they compose with
  shell pipelines; informational commands get formatted panels.
- **Known limitation:** the generic command's JSON auto-detection means a
  purely numeric string argument is sent as a number. For Bitcoin Core
  methods this matches `bitcoin-cli`'s behaviour and is what you want.

## Tests

```bash
cargo test
```

12 unit tests cover the RPC-argument JSON auto-detection, `getnewaddress`
positional-parameter building, error-hint mapping, and difficulty formatting.

## License

MIT
