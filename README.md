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

## What's next

- Declared next milestone: Integration with system profile
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Core System** repositories:

- [SigmaOS-sigma-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-kernel) — SigmaOS microkernel / x86_64 kernel
- [SigmaOS-sigma-sys](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-sys) — SigmaOS syscall ABI & userspace interface
- [SigmaOS-initramfs](https://github.com/AaryanSinghChauhan09/SigmaOS-initramfs) — SigmaOS initramfs builder & hook planner
- [SigmaOS-sigma-bootloader](https://github.com/AaryanSinghChauhan09/SigmaOS-sigma-bootloader) — SigmaOS bootloader
- [SigmaOS-live-installer](https://github.com/AaryanSinghChauhan09/SigmaOS-live-installer) — SigmaOS system installer
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — SigmaOS live & installable ISO builder

## License

GPL-3.0-or-later
