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

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **app-environment** repositories:

- [SigmaOS-crossover](https://github.com/AaryanSinghChauhan09/SigmaOS-crossover) — CrossOver application compatibility bottle manager for SigmaOS
- [SigmaOS-lutris](https://github.com/AaryanSinghChauhan09/SigmaOS-lutris) — Lutris game launcher management for SigmaOS
- [SigmaOS-proton](https://github.com/AaryanSinghChauhan09/SigmaOS-proton) — Proton/Steam Play integration for SigmaOS
- [SigmaOS-raven](https://github.com/AaryanSinghChauhan09/SigmaOS-raven) — Raven sandboxed application environment for SigmaOS
- [SigmaOS-virtualization](https://github.com/AaryanSinghChauhan09/SigmaOS-virtualization) — VirtualBox VM lifecycle management for SigmaOS
