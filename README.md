# mol

`mol` is a local grader for the 42 C Piscine (C00–C13). It compiles your turn-in with `cc -Wall -Wextra -Werror`, compares output with its own test suite, and checks memory errors, forbidden calls, and a few norm warnings.

## Install

From a clone of this repo (no network access required):

```sh
./install.sh
```

That builds the release binary, installs it to `~/.local/bin/mol`, and keeps its cache under `~/.mol`. If `~/.local/bin` is not already on `PATH`, the script adds it to `~/.bashrc` and `~/.zshrc`.

Remove it with `./uninstall.sh` or `mol uninstall`.

## Usage

```sh
mol                  # module detected from the current directory
mol C07              # grade C07 in the current directory
mol run C07 --path projects/c07 --strict
mol --lang fr
mol lang es          # remember the language
mol cache clear
mol version
mol update
```

`--path` defaults to `.`. `--strict` stops at the first failing exercise. `--lang` is `en`, `fr`, or `es` for that run. Otherwise mol uses `MOL_LANG`, then `~/.mol/config`, then `LANG`.

A run prints one line per exercise and a final score. Norm warnings (an unused `#include`, an extra file in the turn-in) are repeated there and do not change the score. A forbidden function, a crash, a timeout, or an AddressSanitizer error does.

`mol update` looks for a release of `kaanbtw/mol`. If the release list cannot be reached, it tells you to rebuild from this clone.

## Examples

```sh
cd c07 && mol
mol C00 --path ~/piscine/c00
mol C10 --lang en --strict
```
