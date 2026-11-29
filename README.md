# SigmaOS-sigma-sh

SigmaOS interactive userspace shell — minimal rescue shell with builtins, pipelines, and glob expansion.

## Features

- **Builtins**: `help`, `ls`, `pwd`, `cd`, `echo`, `cat`, `which`, `history`, `export`, `unset`, `mem`, `ps`, `time`, `launch`, `reboot`, `true`/`false`/`:`/`clear`, `mkdir`/`rmdir`/`rm`/`touch`
- **Redirection**: `>`/`>>` output redirection
- **Pipelines**: `|` between builtins
- **Glob expansion**: `*` pattern matching in arguments
- **PATH resolution**: `launch` resolves bare names through PATH
- **No-std**: fully `#![no_std]` kernel-compatible shell

## Usage

```sh
# Interactive shell
sigma-sh

# Run a command
sigma-sh -c "ls -la"

# Pipeline example
ls / | grep sigma
```

## Architecture

- `src/lib.rs` — core shell implementation with `Io`/`Fs`/`ProcTable` traits
- `src/bin/sh.rs` — main shell binary
- `src/bin/sigma-sh.rs` — alternative entry point
- `src/bin/ps.rs`, `src/bin/cat.rs`, etc. — individual builtin binaries

## Interconnectivity

- `sigmaos-sigma-sys` — syscall ABI & userspace interface
- `sigmaos-initramfs` — initramfs builder that includes the shell
- `sigmaos-sigma-kernel` — kernel that provides the syscall layer

## See Also

Related SigmaOS **Core System** repositories:

- [SigmaOS-sigma-kernel](../SigmaOS-sigma-kernel/README.md) — SigmaOS microkernel / x86_64 kernel
- [SigmaOS-sigma-sys](../SigmaOS-sigma-sys/README.md) — SigmaOS syscall ABI & userspace interface
- [SigmaOS-initramfs](../SigmaOS-initramfs/README.md) — SigmaOS initramfs builder & hook planner
- [SigmaOS-sigma-bootloader](../SigmaOS-sigma-bootloader/README.md) — SigmaOS bootloader
- [SigmaOS-installer](../SigmaOS-installer/README.md) — SigmaOS system installer
- [SigmaOS-ISO](../SigmaOS-ISO/README.md) — SigmaOS live & installable ISO builder

## License

GPL-3.0-or-later
