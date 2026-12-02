# Curated Library

The Library now shows real, explicitly configured launchers. It never scans Steam,
ROM directories or optical drives and never displays sample games. An empty or
missing file produces an empty collection with setup instructions.

Copy `config/library.toml` to `$XDG_CONFIG_HOME/gaming-console/library.toml`
(default `~/.config/gaming-console/library.toml`). Uncomment the template and use
an executable you have installed. Select **Refresh** in the Library to apply file
changes without rebuilding or restarting. Configuration is read again at launch.

Each `[[entries]]` needs a unique `id`, readable `title` and `program`. `program`
is an absolute executable path or an executable found in the session's `PATH`.
`args` are literal arguments; shell syntax, `$HOME` and `~` are not expanded. A
script is appropriate when a launcher needs shell behavior. Optional `env` passes
specific environment variables to that executable. Treat this file as trusted
local configuration, like the Steam launcher configuration.

`source` is `steam1`, `steam2` or `local`. Steam labels use the configured account
names throughout the interface. This is a label: it does not select an account or
implement Steam authentication. To launch a Steam game, configure the executable
or script responsible for the intended environment and game. Isolated Steam
profiles must be addressed by their existing external launcher.

Optional `requires` is an absolute file/directory path. If it is absent from the
filesystem, or the executable is missing/nonexecutable, the entry displays its
unavailable reason. This check does not imply disc detection, game recognition or
that the game is compatible. Selecting an unavailable entry explains the issue.

D-pad or left stick navigates the games, **Cross** launches, and L1/R1 changes tabs.
Collections have six games per page with controller-focusable Previous/Next
buttons; there is no scrolling. Launch presses are debounced and native launch
requests accept only an entry ID, resolving executable arguments from the file.
Native launches require the shell to be focused. Availability is checked again
before launch. Launch failures use the shell's controller-dismissible dialog.

There is currently no on-screen entry editor, discovery, metadata downloading,
artwork, scanning or search. Configure entries with a text editor. Manual launch
integration and real-controller behavior still require testing with the installed
game/environment; the source tests cover parsing, duplicate IDs, literal arguments
and missing required media.

## Planned emulator and physical-media support

The next Library phase adds content-based platform recognition, automatic import from configured folders, emulator selection and physical-disc availability. The current curated-only implementation does not provide these yet. See the [roadmap](../ROADMAP.md) and [emulator/media research](emulation-research.md) for the broad platform shortlist, priority direct-disc work, proposed detection flow and acceptance gates.
