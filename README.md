# mol

`mol` is a local grader for the 42 C Piscine (C00–C13). It compiles your turn-in with `cc -Wall -Wextra -Werror`, compares output with its own test suite, and checks memory errors, forbidden calls, and a few norm warnings.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/kaanbtw/mol/main/install.sh | sh
```

That downloads the latest release for this machine (macOS Intel or Apple Silicon, Linux x86_64 or arm64), installs `mol` to `~/.local/bin`, and puts the test data in `~/.mol`. If `~/.local/bin` is not already on `PATH`, the script adds it to `~/.bashrc` and `~/.zshrc`. If no release binary matches this platform, it builds from source with cargo.

From a clone of this repo:

```sh
./install.sh
```

Remove it with `./uninstall.sh` or `mol uninstall`.

## Usage

```sh
mol                  # module detected from the current directory
mol C07              # grade C07 in the current directory
mol ex00 [ex03 ...]  # grade only those exercises
mol run C07 --path projects/c07 --strict
mol --lang fr
mol lang es          # remember the language
mol cache clear
mol version
mol update
```

`--path` defaults to `.`. `--strict` stops at the first failing exercise. `--lang` is `en`, `fr`, or `es` for that run. Otherwise mol uses `MOL_LANG`, then `~/.mol/config`, then `LANG`.

A run prints one line per exercise (pass or fail, plus a short reason), then a details section for anything that failed or warned, then a totals line with the pass count, fail count, score, and time. On a terminal the exercises are listed immediately: a spinner sits beside the one being tested, queued rows stay dim, and a finished row turns into a pass or fail in place. A pass is green, a failure is red, a warning is yellow, and exercise names and headings are bold. `NO_COLOR` or a pipe turns the color off. Norm warnings (an unused `#include`, an extra file in the turn-in) do not change the score. A forbidden function, a crash, a timeout, or an AddressSanitizer error does. On macOS, leak checks use `leaks`.

```
mol C00

  pass  ex00  ft_putchar
  fail  ex01  ft_print_alphabet  wrong output

details

ex01 · Wrong output
  all
    expected  abcdefghijklmnopqrstuvwxyz\n
    got       abcdefghijklmnopqrstuvwxyz
                                          ^

totals  1 passed · 1 failed · 50/100 · 0.40s · warnings: none
```

`mol update` looks for a release of `kaanbtw/mol`. If the release list cannot be reached, it tells you to rebuild from this clone.

## Examples

```sh
cd c07 && mol
mol C00 --path ~/piscine/c00
mol C10 --lang en --strict
```
