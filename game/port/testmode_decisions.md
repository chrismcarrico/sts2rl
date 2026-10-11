# TestMode decisions

The C# has branches on `TestMode.IsOn` / `TestMode.IsOff`. The default is to port the
**non-test** (`IsOff`) branch. Exceptions, decided by the lead:

| Class | Decision | Why |
|---|---|---|
| `RollingBoulderPower` | test branch (single batched `CreatureCmd.Damage`) | the live branch deals damage as an animation signals each hit |
| `SandpitPower` | test branch | the live branch reads creature node positions |

Blocks under `TestMode.IsOff` that only create VFX/SFX/nodes are presentation and are dropped
like any other presentation code; they need no entry here.
