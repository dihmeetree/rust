# admin-toolbox@@@@

A small operator CLI bundling a few day-to-day utilities:

- **Network diagnostics** — quick reachability checks.
- **Upload store** — read/write small files in a working directory.
- **Account ledger** — a toy double-entry transfer demo.
- **Misc helpers** — record lookups, packet header parsing, config dump.

## Build

```sh
cargo build            # debug
cargo build --release  # release
```

## Usage

```sh
toolbox ping <host>              # ping a host once
toolbox read <name>             # read a file from the upload store
toolbox save <name> <contents>  # write a file to the upload store
toolbox login <user>            # authenticate (password read from stdin) and mint a session token
toolbox transfer <amount> <fee> # move funds from alice to bob
toolbox record <index>          # look up a metrics record by index
toolbox header <len>            # parse a packet header of the given length
toolbox config                  # print integration config
```

The upload store lives in `./data` and is created on first run.
