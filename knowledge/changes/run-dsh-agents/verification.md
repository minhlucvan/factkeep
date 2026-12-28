# Verification

## The trial

Run on 28 December 2026 on a Mac with OrbStack, `dsh` 0.4.0-rc.1 and Node 24.24.0. The rules are in `evals/dsh/RULES.md`, and each line below can be run again from there.

### The walls, without a model

`python3 evals/dsh/walls.py`, 28 seconds: **22 of 22 held.** Files of the computer, the system of the container, more rights, the internet by address and by name, servers on this computer by three ways, another container, looking up names, a host that is not named, a private address behind an allowed name, the key, other paths of the model, processes, memory, five calls at once with room for one, the limit after a new start, and the end with all children.

**Control:** the same addresses were called from an ordinary container. It reached every one of them, also a server that listens only on this computer. So the walls hold because of the closed network and the proxy, and not because nothing was there.

### The protocol, with a stand-in for the model

`python3 evals/dsh/protocol.py`, 15 seconds: 17 of 18.

| Question | Seen |
| --- | --- |
| Ready | 2.2 seconds |
| Memory while it waits | 182 MB |
| Does it ask a person? | No, with the policy `danger-full-access` inside our container |
| Files, AGENTS.md, skills, live work | All there |
| A second message during work | Refused: "a prompt is already in flight" |
| Cancel | The turn ended after 3.2 seconds, and its command too |
| **Cancel, and a program in the background** | **It went on. The design changed** |
| The container killed, then a new one | The session came back with all that was said |
| Factkeep away at the start | No session begins. The design changed |
| The limit is used up | The turn ends at once with our own words, after one try |
| Other places that it tried to reach | None |
| Size of its first call | about 30,000 characters |

### The ten tasks

**Claude Code** with `claude-haiku-5-5`: 10 of 10, 0.039 USD, 16 seconds for a task. With my first words it was 8 of 10. In both misses the words were unclear, so they were made clear before `dsh` saw them (see the rules).

**`dsh`: not run yet.** It needs the key of the model.

## Not run

- A computer with Linux. The containers ran in the small Linux machine of OrbStack.
- A limit for the disk. In the trial nothing held it.
- `cargo xtask verify`. No code of the product changed.
