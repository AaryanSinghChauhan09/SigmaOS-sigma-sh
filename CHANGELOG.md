# Changelog

## Unreleased

### Added

- Implement real no_std utility bins; remove pkg stub (2026-12-07, `3a2af91`)
- Add CONTRIBUTING.md (2026-12-02, `cbfc6cf`)
- Add SECURITY.md (2026-12-02, `2dd5dc9`)
- Add docs directory (2026-12-02, `73256af`)
- Add CHANGELOG.md (2026-12-02, `7c8e758`)
- Add trap EXIT builtin, kill -l, signaled wait-status decoding (2026-11-27, `c542643`)
- Add [[ ]] conditional expressions: &&/||/! combinators, glob ==/!=, =~, -v (2026-11-27, `780ed6c`)
- Add mount/umount builtins: bare mount lists table, 3-arg form mounts (2026-11-27, `2d20be7`)
- Add df builtin: statfs report (Filesystem/Type/Files), Sys::statfs, BUILTIN_NAMES (2026-11-27, `3363a81`)
- Add fork builtin wired to kernel fork(2) (2026-11-27, `8896a9c`)
- Add hostname and arch builtins (2026-11-27, `540061e`)
- Add select loop and . / source builtin (2026-11-27, `5de8eac`)
- Add readonly and local builtins (2026-11-27, `5e07223`)
- Add ${var#pat}/${var%pat} affix trimming (##/%% longest) (2026-11-27, `18c5580`)
- Add ${var op word} parameter expansion (2026-11-27, `aca1c23`)

### Fixed

- add shebang and exec bit to tools-sigmaos.sh (2026-11-29, `a554962`)

### Changed

- Update AGENTS.md with standard format (2026-11-29, `187c54d`)
- Update COMPONENT.toml with detailed metadata (2026-11-29, `2300138`)
- df/mount: recognize FsKind::Proc (kind 4) via fs_kind_name helper (2026-11-27, `4e57b9c`)
- type + builtin builtins, BUILTIN_NAMES table (2026-11-27, `378521b`)
- fc + times builtins (2026-11-27, `6a8bd9c`)
- echo -n/-e/-E/-- flags + backslash escapes (2026-11-27, `3270c12`)
- pushd/popd/dirs + alias/unalias (2026-11-27, `c0f63e2`)
- free + nproc builtins (2026-11-27, `86094ff`)
- id/whoami/groups/tty/printenv/set/yes builtins (2026-11-27, `aa8cbe2`)
- dmesg builtin — kernel ring buffer via DMESG syscall (2026-11-27, `f77e43f`)
- full uname flags — -a/-s/-n/-r/-m/-o (2026-11-27, `93a646e`)
- bare `wait` waits for ANY child (POSIX) (2026-11-27, `ac8ba60`)
- exec builtin — POSIX process image replacement (2026-11-27, `5a1a37e`)
- functions, return, shift, command, positional params (2026-11-26, `6d11343`)
- POSIX command substitution $(...) (2026-11-26, `1c1d131`)
