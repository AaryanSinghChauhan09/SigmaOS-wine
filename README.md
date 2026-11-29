# SigmaOS-wine

**Wine compatibility wrapper management for SigmaOS**

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/Sigma) modular operating system ecosystem.

## Usage

```sh
usage: sigmaos-wine <command> [args]
commands:
  add <name> <path> <win32|win64>
  remove <name>
  enable <name>
  disable <name>
  list
  get <name>
  env <name>                  print WINEPREFIX env for prefix
```

## Development

```bash
cargo test
cargo build --release
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **app-environment** repositories:

- [SigmaOS-crossover](../SigmaOS-crossover/README.md) — CrossOver application compatibility bottle manager for SigmaOS
- [SigmaOS-lutris](../SigmaOS-lutris/README.md) — Lutris game launcher management for SigmaOS
- [SigmaOS-proton](../SigmaOS-proton/README.md) — Proton/Steam Play integration for SigmaOS
- [SigmaOS-raven](../SigmaOS-raven/README.md) — Raven sandboxed application environment for SigmaOS
- [SigmaOS-virtualbox](../SigmaOS-virtualbox/README.md) — VirtualBox VM lifecycle management for SigmaOS
