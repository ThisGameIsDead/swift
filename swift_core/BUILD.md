# swift_core — Build & Link

Rust static library consumed by the Swift C++ loader. Builds a `.lib` on
Windows that the Visual Studio project links against.

## Prerequisites
- Rust toolchain 1.77.2+ (the project was scaffolded with 1.100).
- MSVC toolchain (`rustup default stable-x86_64-pc-windows-msvc`).

## Build

```powershell
cd "C:\Users\ryu\Desktop\Swift Loader\Swift Loader\workspace\rust\swift_core"
cargo build --release
```

The static library lands at:
```
target\release\swift_core.lib
```

## Visual Studio integration

In `Swift Loader\Swift Loader.vcxproj`, add for every configuration/platform:

- **Additional Include Directories** →
  `$(ProjectDir)workspace\rust\swift_core\include`
- **Additional Library Directories** →
  `$(ProjectDir)workspace\rust\swift_core\target\$(Configuration)`  
  (`Debug`/`Release` maps 1:1 to Rust's `debug`/`release` output dir)
- **Additional Dependencies** →
  `swift_core.lib;ntdll.lib;ws2_32.lib;userenv.lib;advapi32.lib;bcrypt.lib;crypt32.lib;secur32.lib;ncrypt.lib;iphlpapi.lib;runtimeobject.lib;propsys.lib;%(AdditionalDependencies)`
- **Linker → Input → Ignore Specific Default Libraries** → leave empty
- **C/C++ → Code Generation → Runtime Library** → `/MT` or `/MD`, matching
  what Rust produces (MSVC default is `/MD`, which is what `cargo build` uses).

A pre-build step runs `cargo build --release` so VS always sees a fresh
`swift_core.lib`:

```xml
<Target Name="BuildRustCore" BeforeTargets="ClCompile">
  <Exec Command="cargo build --release"
        WorkingDirectory="$(ProjectDir)workspace\rust\swift_core"/>
</Target>
```

## Using it from C++

```cpp
#include "swift_core.h"

int main() {
    swift_core_init(nullptr, nullptr);

    char* err = nullptr;
    if (swift_core_proxy_start(&err) != 0) {
        /* handle err, then: */
        swift_core_free_string(err);
    }

    char* rec = nullptr;
    char* err2 = nullptr;
    if (swift_core_spawn_item(23, 0, 0, 0, &rec, &err2) == 0) {
        /* rec is JSON of the SpawnRecord */
        swift_core_free_string(rec);
    } else {
        swift_core_free_string(err2);
    }

    swift_core_proxy_stop(/*revert_hosts=*/1);
    return 0;
}
```

## What this ships (current scope)

- PsyNet MITM proxy (hyper + tokio-rustls; hosts-file pinning; certificate
  injection; WS/UDP relaying). Backed by proxy / psynet / udp_proxy /
  loadout_wire / savedata / integrity / bitpatch / network_dump / applog.
- Item spawner (upk/*). Backups land in `<Save>/Swift Backups/`.
- Prepatched UPK sync from **this project's GitHub Releases**
  (`github.com/ThisGameIsDead/swift`) — never from third-party hosts.

Everything else from the upstream feature set (avatar borders, tracker, palette UI, custom
decals, boost meters, fake ranks, name/credit spoof) is deliberately out of
scope for this initial port. Pull them in iteratively through the same
compat shim.
