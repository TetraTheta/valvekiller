# valvekiller

Rust port of the [`valvekiller` Lua utility](https://github.com/Metastruct/valvekiller).

It looks up the `Valve001` window, opens the owning process, allocates a small
non-executable page in that process, and starts a remote thread at that page to
force a crash dump when the game is stuck in an infinite loop.

## Platform

- Windows only
- Console subsystem executable

The original program printed an error when it could not find `Valve001`, so this
port keeps a console target instead of forcing a windowless subsystem.

## Build

```sh
cargo build --release
```

## Exit codes

- `0`: request sent
- `1`: `Valve001` was not found or the target process could not be opened

## Notes

This port intentionally keeps the original behavior minimal.
Unused Lua-era `LoadLibraryA` lookup logic was dropped because it never affected
execution.
